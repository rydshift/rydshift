//! Types interned as rustc interns them: each distinct type, and each distinct list of them, is
//! one node for the whole process, which every place that holds it shares, so a type a program
//! names in a thousand places is one tree. Two handles are the same type exactly when they are
//! the same node. Each node keeps the hash of what it holds, made once from its parts' hashes, so
//! a type hashes in the same steps in every run: a hash of where a node is would order a table of
//! types otherwise each time.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Type;
use crate::shared::{Writing, read_seen, read_whole, writing, wrote};

/// A type, interned.
#[derive(Clone)]
pub struct Ty(Arc<Node<Type>>);

/// A list of types, interned.
#[derive(Clone)]
pub struct Tys(Arc<Node<Box<[Type]>>>);

struct Node<Held> {
    hash: u64,
    held: Held,
}

/// The nodes made so far, by the hash of what each holds. Nodes live as long as the process, as
/// rustc's live as long as its session.
type Interner<Handle> = LazyLock<Mutex<HashMap<u64, Vec<Handle>>>>;

static TYPES: Interner<Ty> = LazyLock::new(|| Mutex::new(HashMap::new()));
static LISTS: Interner<Tys> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// The hash of `held`, with the same keys in every run.
fn hash_of<Held: Hash + ?Sized>(held: &Held) -> u64 {
    let mut hasher = DefaultHasher::new();
    held.hash(&mut hasher);
    hasher.finish()
}

/// The node of `held` in `interner`, made where none is: `same` says whether a node holds it, and
/// `made` makes the handle of a new one. A poisoned interner holds only whole nodes, as a node is
/// made before it is added, so its nodes are taken as they are.
fn interned<Held: Hash + ?Sized, Handle: Clone>(
    interner: &Interner<Handle>,
    held: &Held,
    same: impl Fn(&Handle) -> bool,
    made: impl FnOnce(u64) -> Handle,
) -> Handle {
    let hash = hash_of(held);
    let mut nodes = interner.lock().unwrap_or_else(PoisonError::into_inner);
    let bucket = nodes.entry(hash).or_default();
    if let Some(found) = bucket.iter().find(|handle| same(handle)) {
        return found.clone();
    }
    let handle = made(hash);
    bucket.push(handle.clone());
    handle
}

impl Ty {
    pub fn new(ty: Type) -> Self {
        interned(
            &TYPES,
            &ty,
            |found| found.0.held == ty,
            |hash| {
                Ty(Arc::new(Node {
                    hash,
                    held: ty.clone(),
                }))
            },
        )
    }

    /// Where the node is, which every handle of the type shares.
    pub fn place(&self) -> usize {
        Arc::as_ptr(&self.0).addr()
    }

    /// The type itself, as a value of its own: its parts stay shared.
    pub fn to_type(&self) -> Type {
        self.0.held.clone()
    }
}

impl Tys {
    pub fn new(types: Vec<Type>) -> Self {
        interned(
            &LISTS,
            types.as_slice(),
            |found| *found.0.held == *types,
            |hash| {
                Tys(Arc::new(Node {
                    hash,
                    held: types.clone().into_boxed_slice(),
                }))
            },
        )
    }

    pub fn empty() -> Self {
        Tys::new(Vec::new())
    }

    pub fn as_slice(&self) -> &[Type] {
        &self.0.held
    }

    /// Where the node is, which every handle of the list shares.
    pub fn place(&self) -> usize {
        Arc::as_ptr(&self.0).addr()
    }
}

impl Deref for Ty {
    type Target = Type;

    fn deref(&self) -> &Type {
        &self.0.held
    }
}

impl Deref for Tys {
    type Target = [Type];

    fn deref(&self) -> &[Type] {
        &self.0.held
    }
}

impl AsRef<Type> for Ty {
    fn as_ref(&self) -> &Type {
        &self.0.held
    }
}

impl From<Type> for Ty {
    fn from(ty: Type) -> Self {
        Ty::new(ty)
    }
}

impl From<Vec<Type>> for Tys {
    fn from(types: Vec<Type>) -> Self {
        Tys::new(types)
    }
}

impl FromIterator<Type> for Tys {
    fn from_iter<Types: IntoIterator<Item = Type>>(types: Types) -> Self {
        Tys::new(types.into_iter().collect())
    }
}

impl Default for Tys {
    fn default() -> Self {
        Tys::empty()
    }
}

impl<'list> IntoIterator for &'list Tys {
    type Item = &'list Type;
    type IntoIter = std::slice::Iter<'list, Type>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.held.iter()
    }
}

/// The types of a list, each as a value of its own: their parts stay shared.
pub struct IntoIter {
    list: Tys,
    next: usize,
}

impl Iterator for IntoIter {
    type Item = Type;

    fn next(&mut self) -> Option<Type> {
        let ty = self.list.0.held.get(self.next)?.clone();
        self.next = self.next.saturating_add(1);
        Some(ty)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.list.0.held.len().saturating_sub(self.next);
        (left, Some(left))
    }
}

impl ExactSizeIterator for IntoIter {}

impl IntoIterator for Tys {
    type Item = Type;
    type IntoIter = IntoIter;

    fn into_iter(self) -> IntoIter {
        IntoIter {
            list: self,
            next: 0,
        }
    }
}

impl PartialEq for Ty {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Ty {}

impl PartialEq for Tys {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Tys {}

impl Hash for Ty {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.0.hash);
    }
}

impl Hash for Tys {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.0.hash);
    }
}

impl fmt::Debug for Ty {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.held.fmt(formatter)
    }
}

impl fmt::Debug for Tys {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.held.fmt(formatter)
    }
}

/// A type or a list as written: whole, or as the number of the same one written before
/// (`crate::shared`). One is numbered once it is written whole, after the types it holds.
#[derive(Serialize)]
enum Written<'held, Held: ?Sized> {
    Type(&'held Held),
    Seen(u32),
}

#[derive(Deserialize)]
enum Read<Held> {
    Type(Held),
    Seen(u32),
}

impl Serialize for Ty {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let place = self.place();
        match writing(|written| &written.types, place) {
            Writing::Seen(number) => Written::<Type>::Seen(number).serialize(serializer),
            Writing::First => {
                let done = Written::Type(&self.0.held).serialize(serializer)?;
                wrote(|written| &mut written.types, place).map_err(S::Error::custom)?;
                Ok(done)
            }
            Writing::Unshared => Written::Type(&self.0.held).serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Ty {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Read::<Type>::deserialize(deserializer)? {
            Read::Type(ty) => {
                let ty = Ty::new(ty);
                read_whole(|read| &mut read.types, &ty);
                Ok(ty)
            }
            Read::Seen(number) => read_seen(|read| &read.types, number).map_err(D::Error::custom),
        }
    }
}

impl Serialize for Tys {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let place = self.place();
        let held: &[Type] = &self.0.held;
        match writing(|written| &written.lists, place) {
            Writing::Seen(number) => Written::<[Type]>::Seen(number).serialize(serializer),
            Writing::First => {
                let done = Written::Type(held).serialize(serializer)?;
                wrote(|written| &mut written.lists, place).map_err(S::Error::custom)?;
                Ok(done)
            }
            Writing::Unshared => Written::Type(held).serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Tys {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Read::<Vec<Type>>::deserialize(deserializer)? {
            Read::Type(types) => {
                let types = Tys::new(types);
                read_whole(|read| &mut read.lists, &types);
                Ok(types)
            }
            Read::Seen(number) => read_seen(|read| &read.lists, number).map_err(D::Error::custom),
        }
    }
}

#[cfg(test)]
mod tests;
