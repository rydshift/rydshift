//! Types interned as rustc interns them: each distinct type, and each distinct list of them, is
//! one node for the whole process, which every place that holds it shares, so a type a program
//! names in a thousand places is one tree. Two handles are the same type exactly when they are
//! the same node. Each node keeps the hash of what it holds, made once from its parts' hashes, so
//! a type hashes in the same steps in every run: a hash of where a node is would order a table of
//! types otherwise each time.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::hash::{BuildHasher, Hash, Hasher};
use std::ops::Deref;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use rustc_hash::FxHasher;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::flags::TypeFlags;
use super::{FloatType, IntType, Type};
use crate::shared::{Entry, Kind, Value, read_shared, write_shared};

/// A type, interned.
#[derive(Clone)]
pub struct Ty(Arc<Node<Type>>);

/// A list of types, interned.
#[derive(Clone)]
pub struct Tys(Arc<Node<Box<[Type]>>>);

struct Node<Held> {
    hash: u64,
    flags: TypeFlags,
    held: Held,
}

/// Identity hasher for pre-hashed `u64` keys so the interner maps do not re-hash hashes.
#[derive(Default, Clone, Copy)]
struct IdentityBuildHasher;

#[derive(Default)]
struct IdentityHasher(u64);

impl Hasher for IdentityHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        let mut hasher = FxHasher::default();
        hasher.write(bytes);
        self.0 = hasher.finish();
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }
}

impl BuildHasher for IdentityBuildHasher {
    type Hasher = IdentityHasher;

    fn build_hasher(&self) -> Self::Hasher {
        IdentityHasher(0)
    }
}

type BucketMap<Handle> = HashMap<u64, Vec<Handle>, IdentityBuildHasher>;

/// The nodes made so far, by the hash of what each holds. Nodes live as long as the process, as
/// rustc's live as long as its session.
type Interner<Handle> = LazyLock<Mutex<BucketMap<Handle>>>;

static TYPES: Interner<Ty> = LazyLock::new(|| Mutex::new(BucketMap::default()));
static LISTS: Interner<Tys> = LazyLock::new(|| Mutex::new(BucketMap::default()));

static EMPTY_LIST: LazyLock<Tys> = LazyLock::new(|| Tys::intern_owned(Vec::new()));

struct Primitives {
    unit: Ty,
    never: Ty,
    bool_ty: Ty,
    char_ty: Ty,
    str_ty: Ty,
    i8_ty: Ty,
    i16_ty: Ty,
    i32_ty: Ty,
    i64_ty: Ty,
    i128_ty: Ty,
    isize_ty: Ty,
    u8_ty: Ty,
    u16_ty: Ty,
    u32_ty: Ty,
    u64_ty: Ty,
    u128_ty: Ty,
    usize_ty: Ty,
    f32_ty: Ty,
    f64_ty: Ty,
}

static PRIMITIVES: LazyLock<Primitives> = LazyLock::new(|| Primitives {
    unit: Ty::intern_owned(Type::Unit),
    never: Ty::intern_owned(Type::Never),
    bool_ty: Ty::intern_owned(Type::Bool),
    char_ty: Ty::intern_owned(Type::Char),
    str_ty: Ty::intern_owned(Type::Str),
    i8_ty: Ty::intern_owned(Type::Int(IntType::I8)),
    i16_ty: Ty::intern_owned(Type::Int(IntType::I16)),
    i32_ty: Ty::intern_owned(Type::Int(IntType::I32)),
    i64_ty: Ty::intern_owned(Type::Int(IntType::I64)),
    i128_ty: Ty::intern_owned(Type::Int(IntType::I128)),
    isize_ty: Ty::intern_owned(Type::Int(IntType::Isize)),
    u8_ty: Ty::intern_owned(Type::Int(IntType::U8)),
    u16_ty: Ty::intern_owned(Type::Int(IntType::U16)),
    u32_ty: Ty::intern_owned(Type::Int(IntType::U32)),
    u64_ty: Ty::intern_owned(Type::Int(IntType::U64)),
    u128_ty: Ty::intern_owned(Type::Int(IntType::U128)),
    usize_ty: Ty::intern_owned(Type::Int(IntType::Usize)),
    f32_ty: Ty::intern_owned(Type::Float(FloatType::F32)),
    f64_ty: Ty::intern_owned(Type::Float(FloatType::F64)),
});

thread_local! {
    static LOCAL_TYPES: RefCell<BucketMap<Ty>> = RefCell::new(BucketMap::default());
    static LOCAL_LISTS: RefCell<BucketMap<Tys>> = RefCell::new(BucketMap::default());
}

/// The hash of `held`, with the same keys in every run.
fn hash_of<Held: Hash + ?Sized>(held: &Held) -> u64 {
    let mut hasher = FxHasher::default();
    held.hash(&mut hasher);
    hasher.finish()
}

/// The node of `held` in `interner`, checked first in the thread-local cache `local`, and made
/// where none is: `same` says whether a node holds it, and `made` consumes `held` to make a new
/// handle without cloning. A poisoned interner holds only whole nodes, as a node is made before it
/// is added, so its nodes are taken as they are.
fn interned<Held, Key: Hash + ?Sized, Handle: Clone>(
    local: &'static std::thread::LocalKey<RefCell<BucketMap<Handle>>>,
    interner: &Interner<Handle>,
    held: Held,
    key: impl Fn(&Held) -> &Key,
    same: impl Fn(&Handle, &Held) -> bool,
    made: impl FnOnce(u64, Held) -> Handle,
) -> Handle {
    let hash = hash_of(key(&held));
    if let Some(found) = local.with_borrow(|cache| {
        cache
            .get(&hash)
            .and_then(|bucket| bucket.iter().find(|handle| same(handle, &held)))
            .cloned()
    }) {
        return found;
    }
    let handle = {
        let mut nodes = interner.lock().unwrap_or_else(PoisonError::into_inner);
        let bucket = nodes.entry(hash).or_default();
        if let Some(found) = bucket.iter().find(|handle| same(handle, &held)) {
            found.clone()
        } else {
            let handle = made(hash, held);
            bucket.push(handle.clone());
            handle
        }
    };
    local.with_borrow_mut(|cache| {
        cache.entry(hash).or_default().push(handle.clone());
    });
    handle
}

impl Ty {
    pub fn new(ty: Type) -> Self {
        match &ty {
            Type::Unit => return PRIMITIVES.unit.clone(),
            Type::Never => return PRIMITIVES.never.clone(),
            Type::Bool => return PRIMITIVES.bool_ty.clone(),
            Type::Char => return PRIMITIVES.char_ty.clone(),
            Type::Str => return PRIMITIVES.str_ty.clone(),
            Type::Int(int_ty) => {
                let prim = match int_ty {
                    IntType::I8 => &PRIMITIVES.i8_ty,
                    IntType::I16 => &PRIMITIVES.i16_ty,
                    IntType::I32 => &PRIMITIVES.i32_ty,
                    IntType::I64 => &PRIMITIVES.i64_ty,
                    IntType::I128 => &PRIMITIVES.i128_ty,
                    IntType::Isize => &PRIMITIVES.isize_ty,
                    IntType::U8 => &PRIMITIVES.u8_ty,
                    IntType::U16 => &PRIMITIVES.u16_ty,
                    IntType::U32 => &PRIMITIVES.u32_ty,
                    IntType::U64 => &PRIMITIVES.u64_ty,
                    IntType::U128 => &PRIMITIVES.u128_ty,
                    IntType::Usize => &PRIMITIVES.usize_ty,
                };
                return prim.clone();
            }
            Type::Float(FloatType::F32) => return PRIMITIVES.f32_ty.clone(),
            Type::Float(FloatType::F64) => return PRIMITIVES.f64_ty.clone(),
            _ => {}
        }
        Self::intern_owned(ty)
    }

    fn intern_owned(ty: Type) -> Self {
        interned(
            &LOCAL_TYPES,
            &TYPES,
            ty,
            |held| held,
            |found, held| found.0.held == *held,
            |hash, held| {
                let flags = TypeFlags::of_type(&held);
                Ty(Arc::new(Node { hash, flags, held }))
            },
        )
    }

    /// Precomputed summary flags of this interned type.
    pub fn flags(&self) -> TypeFlags {
        self.0.flags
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
        if types.is_empty() {
            return EMPTY_LIST.clone();
        }
        Self::intern_owned(types)
    }

    fn intern_owned(types: Vec<Type>) -> Self {
        interned(
            &LOCAL_LISTS,
            &LISTS,
            types,
            Vec::as_slice,
            |found, held| *found.0.held == *held.as_slice(),
            |hash, held| {
                let flags = TypeFlags::of_slice(&held);
                Tys(Arc::new(Node {
                    hash,
                    flags,
                    held: held.into_boxed_slice(),
                }))
            },
        )
    }

    pub fn empty() -> Self {
        EMPTY_LIST.clone()
    }

    /// Precomputed summary flags across all types in this list.
    pub fn flags(&self) -> TypeFlags {
        self.0.flags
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

/// A type or a list as written whole, or as the number of the same one written before
/// (`crate::shared`).
#[derive(Serialize)]
enum Whole<'held, Held: ?Sized> {
    Type(&'held Held),
    Seen(u32),
}

impl Serialize for Ty {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        write_shared(
            serializer,
            Kind::Type,
            self.place(),
            || Value::Type(self.clone()),
            &Entry::Type(&self.0.held),
            |serializer| Whole::Type(&self.0.held).serialize(serializer),
            |serializer, number| Whole::<Type>::Seen(number).serialize(serializer),
        )
    }
}

impl<'de> Deserialize<'de> for Ty {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match read_shared(deserializer, Kind::Type, |ty: Type| {
            Value::Type(Ty::new(ty))
        })? {
            Value::Type(ty) => Ok(ty),
            Value::Proof(_) | Value::List(_) => {
                Err(D::Error::custom("a type read of another kind"))
            }
        }
    }
}

impl Serialize for Tys {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let held: &[Type] = &self.0.held;
        write_shared(
            serializer,
            Kind::List,
            self.place(),
            || Value::List(self.clone()),
            &Entry::List(held),
            |serializer| Whole::Type(held).serialize(serializer),
            |serializer, number| Whole::<[Type]>::Seen(number).serialize(serializer),
        )
    }
}

impl<'de> Deserialize<'de> for Tys {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match read_shared(deserializer, Kind::List, |types: Vec<Type>| {
            Value::List(Tys::new(types))
        })? {
            Value::List(types) => Ok(types),
            Value::Proof(_) | Value::Type(_) => {
                Err(D::Error::custom("a list of types read of another kind"))
            }
        }
    }
}

#[cfg(test)]
mod tests;
