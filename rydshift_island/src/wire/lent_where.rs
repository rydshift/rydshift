//! Where what the island lends a method of the program's lies, written before its bytes: a program
//! that reads addresses reads that of what it is lent as the island would.

use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::{convert::TryFrom, vec::Vec};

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
