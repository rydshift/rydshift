//! Text lent to an island function: read into a string the holder keeps, or placed where the
//! program's allocation of it is.

use crate::__rydshift_extern_core::{slice, str};
use crate::__rydshift_extern_std::mem::ManuallyDrop;
use crate::__rydshift_extern_std::{borrow::ToOwned, boxed::Box, string::String, vec::Vec};

use super::super::allocations::{self, Lasting};
use super::super::cells::{self, Walker};
use super::super::forget::Forget;
use super::super::{
    Decode, Encode, Give, Input, Malformed, TooLong, encode_length, owned_string,
    read_string,
};
use super::runs::{Lodged, lasting};
use super::{Held, Lent};

/// Text as a borrow of it crosses, which has no room beyond it.
pub struct LentString(String);

impl LentString {
    fn read(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let bytes = input.take(length)?;
        let text = std::str::from_utf8(bytes).map_err(|_| Malformed::Text)?;
        Ok(LentString(text.to_owned()))
    }
}

impl Give for LentString {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        Encode::encode(self.0.as_str(), output)
    }
}

impl Forget for LentString {
    fn forget(self) {}

    fn walk(&self, walker: &mut Walker) {
        self.0.walk(walker);
    }
}

impl<'held> Lent<'held> for &'held str {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        let placement = allocations::read_placement(input)?;
        let text = LentString::read(input)?;
        match placement {
            Some((allocation, offset)) => {
                allocations::placed_text(allocation, offset, &text.0, lasting(held))
            }
            None => Ok(held.hold(text).0.as_str()),
        }
    }
}

impl<'held> Lent<'held> for &'held mut str {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        if cells::referred::in_cell() {
            let (number, waits) = cells::referred::numbered(input)?;
            if waits {
                allocations::skip_placement(input)?;
                let text = held.hold_home(number, LentString::read(input)?);
                return Ok(text.0.as_mut_str());
            }
            return cells::referred::read_text_numbered(number, waits, input, None);
        }
        let placement = allocations::read_placement(input)?;
        let text = LentString::read(input)?;
        let Some((allocation, offset)) = placement else {
            return Ok(held.hold_changed(text).into_mut().0.as_mut_str());
        };
        let length = text.0.len();
        let at = allocations::placed(
            allocation,
            offset,
            text.0.as_bytes(),
            length,
            Lasting::Call,
        )?;
        held.hold_changed(ChangingText { at, length });
        // SAFETY: the bytes at `at` are the text's, which is UTF-8; the program lends nothing else
        // of text it lends to change, and the holder reads it again only once the call is over.
        Ok(unsafe { str::from_utf8_unchecked_mut(slice::from_raw_parts_mut(at, length)) })
    }
}

/// Text in the island's copy the function was lent to change, given back as it left it: as text of
/// its own, since it is no longer what the program lent.
struct ChangingText {
    at: *mut u8,
    length: usize,
}

impl ChangingText {
    fn text(&self) -> &str {
        // SAFETY: the copy holds the bytes while the call lasts, which safe code left UTF-8, and
        // what the function was lent of them is no longer used where they are read.
        unsafe {
            str::from_utf8_unchecked(slice::from_raw_parts(self.at.cast_const(), self.length))
        }
    }
}

impl Give for ChangingText {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        allocations::write_unplaced(output)?;
        encode_length(self.length, output)?;
        output.extend_from_slice(self.text().as_bytes());
        Ok(())
    }
}

impl Forget for ChangingText {
    fn forget(self) {}

    fn walk(&self, walker: &mut Walker) {
        walker.text(self.text());
    }
}

/// A string is read as the value it is, and one behind a shared reference where the program's
/// buffer of it is, where that says.
impl<'held> Lent<'held> for String {
    fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
        String::decode(input)
    }

    fn lend_shared(input: &mut Input<'_>, held: &'held Held) -> Result<&'held Self, Malformed> {
        let (placement, text, capacity) = read_string(input)?;
        let Some((allocation, offset)) = placement else {
            return owned_string(text, capacity).map(|text| held.hold(text));
        };
        let bytes = text.as_bytes();
        let at = allocations::placed(allocation, offset, bytes, capacity, lasting(held))?;
        // SAFETY: the copy has room for `capacity` bytes from `at`, the first of which are the
        // text's; only a shared reference to the string is lent, so it never grows, nor is it
        // dropped.
        let lodged = unsafe { String::from_raw_parts(at, text.len(), capacity) };
        Ok(&held.hold(Lodged(ManuallyDrop::new(lodged))).0)
    }
}

impl<'held> Lent<'held> for Box<str> {
    fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
        Box::<str>::decode(input)
    }

    fn lend_shared(input: &mut Input<'_>, held: &'held Held) -> Result<&'held Self, Malformed> {
        let placement = allocations::read_placement(input)?;
        let LentString(text) = LentString::read(input)?;
        let Some((allocation, offset)) = placement else {
            return Ok(held.hold(text.into_boxed_str()));
        };
        let length = text.len();
        let at = allocations::placed(allocation, offset, text.as_bytes(), length, lasting(held))?;
        // SAFETY: the copy holds the text's bytes at `at`; only a shared reference to the box is
        // lent, which is never dropped.
        let boxed = unsafe {
            Box::from_raw(str::from_utf8_unchecked_mut(slice::from_raw_parts_mut(at, length)))
        };
        Ok(&held.hold(Lodged(ManuallyDrop::new(boxed))).0)
    }
}
