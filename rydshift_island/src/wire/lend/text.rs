//! Text lent to an island function: read into a string the holder keeps, or placed where the
//! program's allocation of it is.

use crate::__rydshift_extern_std::{borrow::ToOwned, string::String, vec::Vec};

use super::super::allocations::{self, Lasting};
use super::super::cells::{self, Walker};
use super::super::forget::Forget;
use super::super::{Encode, Give, Input, Malformed, TooLong};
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
                let lasting = if held.is_answered {
                    Lasting::Longer
                } else {
                    Lasting::Call
                };
                allocations::placed(allocation, offset, &text.0, lasting)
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
        allocations::skip_placement(input)?;
        LentString::read(input).map(|text| held.hold_changed(text).into_mut().0.as_mut_str())
    }
}
