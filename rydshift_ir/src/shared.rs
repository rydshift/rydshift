//! Values serialized shared: within `sharing`, a proof or an interned type a value holds in many
//! places is written the first time whole and each later time as the number it was written as,
//! and read back as the one value again. Each kind is numbered on its own, by the place of the
//! value it is written of; a value written outside `sharing` is always written whole.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::call::Proof;
use crate::types::{Ty, Tys};

/// The number each value written so far was written as, by its place, of each kind.
#[derive(Default)]
pub(crate) struct Written {
    pub(crate) proofs: HashMap<usize, u32>,
    pub(crate) types: HashMap<usize, u32>,
    pub(crate) lists: HashMap<usize, u32>,
}

/// Each value read so far, at the number it was written as, of each kind.
#[derive(Default)]
pub(crate) struct Read {
    pub(crate) proofs: Vec<Proof>,
    pub(crate) types: Vec<Ty>,
    pub(crate) lists: Vec<Tys>,
}

thread_local! {
    static WRITTEN: RefCell<Option<Written>> = const { RefCell::new(None) };
    static READ: RefCell<Option<Read>> = const { RefCell::new(None) };
}

/// What `body` makes, with each proof and type it serializes or deserializes shared. A value
/// written within it is read back within it, as the numbers it holds are of values written
/// before them.
pub fn sharing<Made>(body: impl FnOnce() -> Made) -> Made {
    let written = WRITTEN.replace(Some(Written::default()));
    let read = READ.replace(Some(Read::default()));
    let made = body();
    WRITTEN.replace(written);
    READ.replace(read);
    made
}

/// What `body` makes, with each value it serializes shared within `written`, which it goes on
/// filling, in place of the scope around it: a value written to a file of its own, a piece at a
/// time, inside the writing of another.
pub(crate) fn writing_within<Made>(written: &mut Written, body: impl FnOnce() -> Made) -> Made {
    let outer = WRITTEN.replace(Some(std::mem::take(written)));
    let made = body();
    if let Some(filled) = WRITTEN.replace(outer) {
        *written = filled;
    }
    made
}

/// Where a value of the kind `table` picks is written: as the number it was written as, or whole
/// the first time, or whole outside `sharing`.
pub(crate) enum Writing {
    Seen(u32),
    First,
    Unshared,
}

pub(crate) fn writing(table: fn(&Written) -> &HashMap<usize, u32>, place: usize) -> Writing {
    WRITTEN.with_borrow(|written| match written {
        None => Writing::Unshared,
        Some(written) => table(written)
            .get(&place)
            .map_or(Writing::First, |number| Writing::Seen(*number)),
    })
}

/// Records that the value at `place` was written whole, as the next number of its kind.
pub(crate) fn wrote(
    table: fn(&mut Written) -> &mut HashMap<usize, u32>,
    place: usize,
) -> Result<(), &'static str> {
    WRITTEN.with_borrow_mut(|written| {
        let written = table(
            written
                .as_mut()
                .ok_or("values stopped being shared while one was written")?,
        );
        let number =
            u32::try_from(written.len()).map_err(|_| "more values than can be numbered")?;
        written.insert(place, number);
        Ok(())
    })
}

/// Records `value`, read whole, as the next number of its kind, where values are read shared.
pub(crate) fn read_whole<Value: Clone>(table: fn(&mut Read) -> &mut Vec<Value>, value: &Value) {
    READ.with_borrow_mut(|read| {
        if let Some(read) = read {
            table(read).push(value.clone());
        }
    });
}

/// The value of its kind read as `number`.
pub(crate) fn read_seen<Value: Clone>(
    table: fn(&Read) -> &Vec<Value>,
    number: u32,
) -> Result<Value, String> {
    READ.with_borrow(|read| {
        let read = read
            .as_ref()
            .ok_or("a value written shared is read outside `sharing`")?;
        usize::try_from(number)
            .ok()
            .and_then(|number| table(read).get(number))
            .cloned()
            .ok_or_else(|| format!("no value was written as {number}"))
    })
}
