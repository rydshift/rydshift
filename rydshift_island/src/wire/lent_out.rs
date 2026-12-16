//! What the island lends the program to change for a call of one of the program's methods. The
//! program may change the value, put another in its place, or keep or drop what it replaced, so
//! the value is the program's while the call runs, and the place is given what the program left
//! there as the call ends, whether it returned or panicked.

use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::io::IoSliceMut;
use crate::__rydshift_extern_std::{boxed::Box, io::Write, vec::Vec};

use super::island_values::{self, Table};
use super::{Decode, Encode, Give, Input, Malformed, TooLong, handle};

/// A place lent to the program, whose value is elsewhere until `settle` puts one back.
pub struct LentOut<Back> {
    back: Back,
    is_empty: bool,
}

impl<Back: FnMut(&mut Input<'_>) -> Result<(), Malformed>> LentOut<Back> {
    fn of(back: Back) -> Self {
        LentOut {
            back,
            is_empty: true,
        }
    }

    /// Puts in the place what the program left there, read from `left`.
    pub fn settle(&mut self, left: &mut Input<'_>) -> Result<(), Malformed> {
        (self.back)(left)?;
        self.is_empty = false;
        Ok(())
    }
}

impl<Back> Drop for LentOut<Back> {
    fn drop(&mut self) {
        if self.is_empty {
            // What holds the place would read a value that is gone, so nothing may unwind past it.
            let _unheard = crate::__rydshift_extern_std::io::stderr().write_all(
                b"rydshift: the program gave back nothing of what an island lent it to change\n",
            );
            crate::__rydshift_extern_std::process::abort();
        }
    }
}

/// Lends the value in `place` by its bytes, which `read` reads what the program left of.
pub fn lend<'place, Value: Give, Read: FnMut(&mut Input<'_>) -> Result<Value, Malformed>>(
    place: &'place mut Value,
    input: &mut Vec<u8>,
    mut read: Read,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, Value, Read>>,
    TooLong,
> {
    // SAFETY: nothing reads the place until `settle` writes a value there: the process ends
    // where none is written.
    let value = unsafe { ptr::read(place) };
    let lent = LentOut::of(move |left: &mut Input<'_>| {
        let value = read(left)?;
        // SAFETY: the value that was there is another's.
        unsafe { ptr::write(place, value) };
        Ok(())
    });
    value.give(input)?;
    Ok(lent)
}

/// Lends the elements in `place` as `lend` lends a value.
pub fn lend_slice<
    'place,
    Element: Give,
    Read: FnMut(&mut Input<'_>) -> Result<Box<[Element]>, Malformed>,
>(
    place: &'place mut [Element],
    input: &mut Vec<u8>,
    mut read: Read,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, Element, Read>>,
    TooLong,
> {
    // SAFETY: as in `lend`, for each element.
    let elements: Box<[Element]> = place
        .iter()
        .map(|element| unsafe { ptr::read(element) })
        .collect();
    let lent = LentOut::of(move |left: &mut Input<'_>| {
        let elements = read(left)?;
        if elements.len() != place.len() {
            return Err(Malformed::Length);
        }
        for (held, element) in place.iter_mut().zip(Vec::from(elements)) {
            // SAFETY: as in `lend`.
            unsafe { ptr::write(held, element) };
        }
        Ok(())
    });
    elements.give(input)?;
    Ok(lent)
}

/// Lends the text in `place`, which is as long once it is changed.
pub fn lend_str<'place>(
    place: &'place mut str,
    input: &mut Vec<u8>,
) -> Result<LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place>>, TooLong> {
    (*place).encode(input)?;
    Ok(LentOut::of(move |left: &mut Input<'_>| {
        let text = Box::<str>::decode(left)?;
        if text.len() != place.len() {
            return Err(Malformed::Length);
        }
        // SAFETY: the whole text is written over with text as long.
        unsafe { place.as_bytes_mut() }.copy_from_slice(text.as_bytes());
        Ok(())
    }))
}

/// Lends the value in `place` as an island value, whose functions are `table`'s.
pub fn lend_island_value<'place, Kind: Table, Value>(
    place: &'place mut Value,
    table: Kind,
    input: &mut Vec<u8>,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, Kind, Value>>,
    TooLong,
> {
    // SAFETY: as in `lend`.
    let value = unsafe { ptr::read(place) };
    let lent = LentOut::of(move |left: &mut Input<'_>| {
        let value = island_values::take::<Kind, Value>(u64::decode(left)?)?;
        // SAFETY: as in `lend`.
        unsafe { ptr::write(place, value) };
        Ok(())
    });
    island_values::give(value, table).encode(input)?;
    Ok(lent)
}

/// Lends the value in `place`, which stays in the island, by its handle.
pub fn lend_kept<'place, Value>(
    place: &'place mut Value,
    input: &mut Vec<u8>,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, Value>>,
    TooLong,
> {
    // SAFETY: as in `lend`.
    let value = unsafe { ptr::read(place) };
    let lent = LentOut::of(move |left: &mut Input<'_>| {
        // SAFETY: the program gives up the value it left, of the place's type, which the island
        // gave it by a handle.
        let value = unsafe { handle::take::<Value>(handle::Address::decode(left)?) };
        // SAFETY: as in `lend`.
        unsafe { ptr::write(place, value) };
        Ok(())
    });
    handle::give(value).encode(input)?;
    Ok(lent)
}
