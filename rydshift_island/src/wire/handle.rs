//! A value that stays in the island: the host holds it by the address of the box it was moved
//! into, and hands that address back to lend the value, to give it back, or to drop it. An
//! address is the island's own `usize`, written as its bytes. A slice of values the island
//! keeps stays where it is, and the host is lent where its elements start and how many there
//! are.

use std::{ptr, slice};

use super::{Decode, Encode, Input, Malformed, TooLong};

/// Where a value the host holds is in the island's memory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Address(pub usize);

impl Encode for Address {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        output.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
}

impl Decode for Address {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        input.array().map(usize::from_le_bytes).map(Address)
    }
}

/// Moves `value` into a box of its own, for the host to hold by the box's address.
pub fn give<Value>(value: Value) -> Address {
    Address(Box::into_raw(Box::new(value)).expose_provenance())
}

/// The address of a value the island keeps, which the host is lent for as long as whatever
/// the value is borrowed from.
pub fn show<Value>(value: &Value) -> Address {
    Address(ptr::from_ref(value).expose_provenance())
}

/// The value at `address`, which the host gives back to the island.
///
/// # Safety
///
/// `address` was given by [`give`] for a `Value`, and is not handed back again.
pub unsafe fn take<Value>(address: Address) -> Value {
    // SAFETY: the box at `address` was made for a `Value` by `give`, and the caller hands it
    // over: nothing else holds it.
    *unsafe { Box::from_raw(ptr::with_exposed_provenance_mut::<Value>(address.0)) }
}

/// The value at `address`, lent.
///
/// # Safety
///
/// `address` is a `Value`'s, given by [`give`] or [`show`], and the value is neither dropped
/// nor changed while the borrow lasts.
pub unsafe fn borrow<'value, Value>(address: Address) -> &'value Value {
    // SAFETY: `address` is a live `Value` that nothing changes while it is lent, as the caller
    // promises.
    unsafe { &*ptr::with_exposed_provenance::<Value>(address.0) }
}

/// The value at `address`, lent to be changed.
///
/// # Safety
///
/// `address` is a `Value`'s, given by [`give`] or [`show`], and nothing else reaches the value
/// while the borrow lasts.
pub unsafe fn borrow_mut<'value, Value>(address: Address) -> &'value mut Value {
    // SAFETY: `address` is a live `Value` that only this borrow reaches, as the caller
    // promises.
    unsafe { &mut *ptr::with_exposed_provenance_mut::<Value>(address.0) }
}

/// Drops the value at `address`, which the host held and holds no more.
///
/// # Safety
///
/// As for [`take`].
pub unsafe fn release<Value>(address: Address) {
    // SAFETY: the caller's promise is `take`'s.
    drop(unsafe { take::<Value>(address) });
}

/// Where the elements of a slice of values the island keeps start, and how many there are: the
/// island's own `usize`s, written as their bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Elements {
    pub start: Address,
    pub length: usize,
}

impl Encode for Elements {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.start.encode(output)?;
        output.extend_from_slice(&self.length.to_le_bytes());
        Ok(())
    }
}

impl Decode for Elements {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let start = Address::decode(input)?;
        let length = input.array().map(usize::from_le_bytes)?;
        Ok(Elements { start, length })
    }
}

/// Where the elements of `values` are, which the host is lent for as long as whatever the
/// slice is borrowed from.
pub fn show_elements<Value>(values: &[Value]) -> Elements {
    Elements {
        start: Address(values.as_ptr().expose_provenance()),
        length: values.len(),
    }
}

/// The slice at `elements`, lent.
///
/// # Safety
///
/// `elements` was given by [`show_elements`] for a slice of `Value`s that is neither dropped
/// nor changed while the borrow lasts.
pub unsafe fn borrow_elements<'value, Value>(elements: Elements) -> &'value [Value] {
    // SAFETY: `elements` is a live slice of `Value`s that nothing changes while it is lent, as
    // the caller promises; its start is aligned and not null even where it holds none.
    unsafe {
        slice::from_raw_parts(
            ptr::with_exposed_provenance::<Value>(elements.start.0),
            elements.length,
        )
    }
}

/// The slice at `elements`, lent to be changed.
///
/// # Safety
///
/// `elements` was given by [`show_elements`] for a slice of `Value`s the host was lent
/// mutably, and nothing else reaches it while the borrow lasts.
pub unsafe fn borrow_elements_mut<'value, Value>(elements: Elements) -> &'value mut [Value] {
    // SAFETY: `elements` is a live slice of `Value`s that only this borrow reaches, as the
    // caller promises; its start is aligned and not null even where it holds none.
    unsafe {
        slice::from_raw_parts_mut(
            ptr::with_exposed_provenance_mut::<Value>(elements.start.0),
            elements.length,
        )
    }
}
