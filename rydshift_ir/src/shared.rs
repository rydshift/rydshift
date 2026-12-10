//! Values serialized shared: a proof or an interned type a value holds in many places is written
//! once. Within `sharing`, each is written the first time whole and each later time as the number
//! it was written as, and read back as the one value again; each kind is numbered on its own, by
//! the place of the value. Within `pooled`, each is written to a pool beside what holds it, and
//! everywhere as its number in the pool, so a reader decodes it where it meets the number, the
//! first time, and never decodes what it does not meet (`pool.rs`). A value written outside both
//! is written whole.

mod pool;

use std::cell::RefCell;
use std::rc::Rc;

use rustc_hash::FxHashMap;
use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub use pool::RecordPlace;
pub(crate) use pool::{Pool, PoolReader};

use crate::call::{Proof, ProofNode};
use crate::types::{Ty, Type, Tys};

/// The number each value written so far was written as, by its place, of each kind. It holds each
/// value it numbers, so that no other value takes its place while it is written: what it is
/// written within may drop a value once that is written.
#[derive(Default)]
pub(crate) struct Written {
    proofs: FxHashMap<usize, u32>,
    types: FxHashMap<usize, u32>,
    lists: FxHashMap<usize, u32>,
    held: Vec<Value>,
}

impl Written {
    fn table(&mut self, kind: Kind) -> &mut FxHashMap<usize, u32> {
        match kind {
            Kind::Proof => &mut self.proofs,
            Kind::Type => &mut self.types,
            Kind::List => &mut self.lists,
        }
    }
}

/// Each value read so far, at the number it was written as, of each kind.
#[derive(Default)]
struct Read {
    proofs: Vec<Proof>,
    types: Vec<Ty>,
    lists: Vec<Tys>,
}

/// The kinds of value written shared.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Kind {
    Proof,
    Type,
    List,
}

/// A value written shared.
#[derive(Clone)]
pub(crate) enum Value {
    Proof(Proof),
    Type(Ty),
    List(Tys),
}

impl Value {
    const fn kind(&self) -> Kind {
        match self {
            Self::Proof(_) => Kind::Proof,
            Self::Type(_) => Kind::Type,
            Self::List(_) => Kind::List,
        }
    }

    /// Where the value is, which the values of its kind are numbered by.
    fn place(&self) -> usize {
        match self {
            Self::Proof(proof) => proof.place(),
            Self::Type(ty) => ty.place(),
            Self::List(list) => list.place(),
        }
    }
}

/// What a value of the pool holds, as written.
#[derive(Serialize)]
pub(crate) enum Entry<'value> {
    Proof(&'value ProofNode),
    Type(&'value Type),
    List(&'value [Type]),
}

#[derive(Deserialize)]
enum EntryRead {
    Proof(Box<ProofNode>),
    Type(Type),
    List(Vec<Type>),
}

impl EntryRead {
    fn value(self) -> Value {
        match self {
            Self::Proof(node) => Value::Proof(Proof::new(*node)),
            Self::Type(ty) => Value::Type(Ty::new(ty)),
            Self::List(types) => Value::List(Tys::new(types)),
        }
    }
}

enum Writing {
    Inline(Written),
    Pooled(Pool),
}

enum Reading {
    Inline(Read),
    Pooled(Rc<PoolReader>),
}

thread_local! {
    static WRITING: RefCell<Option<Writing>> = const { RefCell::new(None) };
    static READING: RefCell<Option<Reading>> = const { RefCell::new(None) };
    static SCRATCH: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

/// Runs `body` with a reusable byte buffer, safe under arbitrary re-entrancy.
pub(crate) fn with_scratch<ResultValue>(
    body: impl FnOnce(&mut Vec<u8>) -> ResultValue,
) -> ResultValue {
    let mut buffer = SCRATCH.with_borrow_mut(Vec::pop).unwrap_or_default();
    buffer.clear();
    let result = body(&mut buffer);
    if buffer.capacity() <= (1 << 20) {
        SCRATCH.with_borrow_mut(|stack| stack.push(buffer));
    }
    result
}

/// What `body` makes, with each proof and type it serializes or deserializes shared. A value
/// written within it is read back within it, as the numbers it holds are of values written
/// before them.
pub fn sharing<Made>(body: impl FnOnce() -> Made) -> Made {
    let written = WRITING.replace(Some(Writing::Inline(Written::default())));
    let read = READING.replace(Some(Reading::Inline(Read::default())));
    let made = body();
    WRITING.replace(written);
    READING.replace(read);
    made
}

/// What `body` makes, with each value it serializes written to `pool`, and `pool` as it is after.
pub(crate) fn pooled<Made>(pool: Pool, body: impl FnOnce() -> Made) -> (Made, Option<Pool>) {
    let outer = WRITING.replace(Some(Writing::Pooled(pool)));
    let made = body();
    let pool = match WRITING.replace(outer) {
        Some(Writing::Pooled(pool)) => Some(pool),
        Some(Writing::Inline(_)) | None => None,
    };
    (made, pool)
}

/// What `body` makes, with each value it deserializes as a number read from `reader`.
pub(crate) fn reading_pooled<Made>(reader: &Rc<PoolReader>, body: impl FnOnce() -> Made) -> Made {
    let outer = READING.replace(Some(Reading::Pooled(Rc::clone(reader))));
    let made = body();
    READING.replace(outer);
    made
}

/// How a value is written.
pub(crate) enum Sharing {
    /// As the number it was written as before.
    Seen(u32),
    /// Whole, the first time within `sharing`: `wrote` numbers it once it is written.
    First,
    /// Whole, outside both scopes.
    Unshared,
    /// As its number in the pool, where `pool` writes it the first time.
    Pooled,
}

/// How the value of `kind` at `place` is written.
pub(crate) fn sharing_of(kind: Kind, place: usize) -> Sharing {
    WRITING.with_borrow_mut(|writing| match writing {
        None => Sharing::Unshared,
        Some(Writing::Inline(written)) => written
            .table(kind)
            .get(&place)
            .map_or(Sharing::First, |number| Sharing::Seen(*number)),
        Some(Writing::Pooled(pool)) => pool
            .number(kind, place)
            .map_or(Sharing::Pooled, Sharing::Seen),
    })
}

/// Records that `value` was written whole, as the next number of its kind.
pub(crate) fn wrote(value: Value) -> Result<(), String> {
    WRITING.with_borrow_mut(|writing| {
        let Some(Writing::Inline(written)) = writing else {
            return Err("values stopped being shared while one was written".to_string());
        };
        let table = written.table(value.kind());
        let number = u32::try_from(table.len())
            .map_err(|error| format!("more values than can be numbered: {error}"))?;
        table.insert(value.place(), number);
        written.held.push(value);
        Ok(())
    })
}

/// Writes the value of `kind` at `place`, which holds `entry`, to the pool, and gives its number.
/// What it holds is written first, the values it holds among it.
pub(crate) fn pool(kind: Kind, place: usize, entry: &Entry<'_>) -> Result<u32, String> {
    with_scratch(|bytes| {
        crate::wire::to_buf(entry, bytes).map_err(|error| error.to_string())?;
        WRITING.with_borrow_mut(|writing| match writing {
            Some(Writing::Pooled(pool)) => pool.add(kind, place, bytes),
            Some(Writing::Inline(_)) | None => {
                Err("values stopped being pooled while one was written".to_string())
            }
        })
    })
}

/// Writes `record` as the next record of the pool values are written to, and gives where it is.
pub(crate) fn record(record: &[u8]) -> Result<RecordPlace, String> {
    WRITING.with_borrow_mut(|writing| match writing {
        Some(Writing::Pooled(pool)) => pool.record(record),
        Some(Writing::Inline(_)) | None => Err("a record was written outside a pool".to_string()),
    })
}

/// Records `value`, read whole, as the next number of its kind, where values are read shared.
pub(crate) fn read_whole(value: &Value) {
    READING.with_borrow_mut(|reading| {
        if let Some(Reading::Inline(read)) = reading {
            match value {
                Value::Proof(proof) => read.proofs.push(proof.clone()),
                Value::Type(ty) => read.types.push(ty.clone()),
                Value::List(list) => read.lists.push(list.clone()),
            }
        }
    });
}

/// The value of `kind` read as `number`: among those read before, or from the pool.
pub(crate) fn read_seen(kind: Kind, number: u32) -> Result<Value, String> {
    let pooled = READING.with_borrow(|reading| match reading {
        None => Err("a value written shared is read outside `sharing`".to_string()),
        Some(Reading::Pooled(reader)) => Ok(Err(Rc::clone(reader))),
        Some(Reading::Inline(read)) => {
            let at = usize::try_from(number).ok();
            let value = match kind {
                Kind::Proof => at
                    .and_then(|at| read.proofs.get(at))
                    .cloned()
                    .map(Value::Proof),
                Kind::Type => at
                    .and_then(|at| read.types.get(at))
                    .cloned()
                    .map(Value::Type),
                Kind::List => at
                    .and_then(|at| read.lists.get(at))
                    .cloned()
                    .map(Value::List),
            };
            Ok(Ok(value.ok_or_else(|| {
                format!("no value was written as {number}")
            })?))
        }
    })?;
    // A value of the pool is decoded with no table borrowed, as what it holds is read the same way.
    let value = match pooled {
        Ok(value) => value,
        Err(reader) => PoolReader::value(&reader, number)?,
    };
    if value.kind() == kind {
        Ok(value)
    } else {
        Err(format!(
            "the value written as {number} is not of the kind read"
        ))
    }
}

/// Writes the value of `kind` at `place`, which holds `entry`, as `sharing_of` says: `whole`
/// writes it whole and `seen` as a number. `value` is only constructed on `Sharing::First`, so
/// already-seen, unshared, and pooled values pay no `Arc::clone`.
pub(crate) fn write_shared<S: Serializer>(
    serializer: S,
    kind: Kind,
    place: usize,
    value: impl FnOnce() -> Value,
    entry: &Entry<'_>,
    whole: impl FnOnce(S) -> Result<S::Ok, S::Error>,
    seen: impl FnOnce(S, u32) -> Result<S::Ok, S::Error>,
) -> Result<S::Ok, S::Error> {
    match sharing_of(kind, place) {
        Sharing::Seen(number) => seen(serializer, number),
        Sharing::First => {
            let done = whole(serializer)?;
            wrote(value()).map_err(S::Error::custom)?;
            Ok(done)
        }
        Sharing::Unshared => whole(serializer),
        Sharing::Pooled => {
            let number = pool(kind, place, entry).map_err(S::Error::custom)?;
            seen(serializer, number)
        }
    }
}

/// A shared value as written: whole, or as a number.
#[derive(Deserialize)]
enum Shared<Whole> {
    #[serde(alias = "Proof")]
    Type(Whole),
    Seen(u32),
}

/// Reads a value of `kind` written by `write_shared`: `made` makes the value of what is written
/// whole.
pub(crate) fn read_shared<'de, D: Deserializer<'de>, Whole: Deserialize<'de>>(
    deserializer: D,
    kind: Kind,
    made: impl FnOnce(Whole) -> Value,
) -> Result<Value, D::Error> {
    match Shared::<Whole>::deserialize(deserializer)? {
        Shared::Type(whole) => {
            let value = made(whole);
            read_whole(&value);
            Ok(value)
        }
        Shared::Seen(number) => read_seen(kind, number).map_err(D::Error::custom),
    }
}

#[cfg(test)]
mod tests;
