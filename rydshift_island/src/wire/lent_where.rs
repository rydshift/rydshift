//! Where what the island lends a method of the program's lies, written before its bytes: a program
//! that reads addresses reads that of what it is lent as the island would. Text and runs of the
//! island's own inside it, or inside what it moves to such a program, say where they lie too
//! (`allocations::write_placement`, `allocations::write_island_run`).

use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::{convert::TryFrom, thread_local, vec::Vec};

use super::{Encode, TooLong};

/// What a reference may be lent to: the size and the alignment of it, or of each of its elements.
pub trait Lies {
    fn element() -> (usize, usize);
}

impl<Value> Lies for Value {
    fn element() -> (usize, usize) {
        (size_of::<Value>(), align_of::<Value>())
    }
}

impl<Element> Lies for [Element] {
    fn element() -> (usize, usize) {
        (size_of::<Element>(), align_of::<Element>())
    }
}

impl Lies for str {
    fn element() -> (usize, usize) {
        (1, 1)
    }
}

/// Writes where `value` lies and how its elements do.
pub fn lent_where<Value: Lies + ?Sized>(
    value: &Value,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    let (size, align) = Value::element();
    for measure in [ptr::from_ref(value).cast::<()>().addr(), size, align] {
        u64::try_from(measure)
            .map_err(|_| TooLong(measure))?
            .encode(output)?;
    }
    Ok(())
}

/// Writes where `value` lies, then `value` as the shared reference it is, which lends its cells
/// rather than giving copies; each text of the island's own in it says where it lies.
pub fn lent<Value: Lies + Encode + ?Sized>(
    value: &Value,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    lent_where(value, output)?;
    addressed(|| Encode::encode(&value, output))
}

thread_local! {
    /// How deep the values being written are inside what the island lends a method of a program
    /// that reads addresses.
    static ADDRESSED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Writes what `body` writes as what the island lends or moves to a method of a program that reads
/// addresses.
pub fn addressed<Answer>(body: impl FnOnce() -> Answer) -> Answer {
    /// Lowers the depth as the write ends, however it ends.
    struct Ended;
    impl Drop for Ended {
        fn drop(&mut self) {
            ADDRESSED.with(|depth| depth.set(depth.get().saturating_sub(1)));
        }
    }
    ADDRESSED.with(|depth| depth.set(depth.get().saturating_add(1)));
    let _ended = Ended;
    body()
}

/// Whether what is being written is inside what the island lends a method of a program that reads
/// addresses, where its own text says where it lies.
pub(super) fn is_addressed() -> bool {
    ADDRESSED.with(|depth| depth.get() > 0)
}
