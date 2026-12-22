//! Slices lent to an island function, whose elements are each lent as their type is.

use crate::__rydshift_extern_std::vec::Vec;

use super::super::cells::{self, Walker};
use super::super::forget::Forget;
use super::super::input::RunLength;
use super::super::parts::take_elements;
use super::super::{Give, Input, Malformed, TooLong, encode_length};
use super::{Held, Lent};

/// Elements as a borrow of a slice crosses: no room beyond them, and no layout.
pub(super) struct LentVec<Element>(pub(super) Vec<Element>);

impl<'held, Element: Lent<'held>> LentVec<Element> {
    pub(super) fn read(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        let RunLength { length, .. } = input.run_length()?;
        take_elements(input, length, |input| Element::lend(input, held)).map(LentVec)
    }
}

/// Each element is moved, as a slice lent to change writes them back.
impl<Element: Give> Give for LentVec<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.0.len(), output)?;
        self.0
            .into_iter()
            .try_for_each(|element| element.give(output))
    }
}

impl<Element: Forget> Forget for LentVec<Element> {
    fn forget(self) {
        self.0.forget();
    }

    fn walk(&self, walker: &mut Walker) {
        self.0.walk(walker);
    }
}

impl<'held, Element: Lent<'held> + Forget> Lent<'held> for &'held [Element] {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        Element::lend_elements(input, held)
    }
}

impl<'held, Element: Lent<'held> + Give + Forget> Lent<'held> for &'held mut [Element] {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        if cells::referred::in_cell() {
            let (number, waits) = cells::referred::numbered(input)?;
            if waits {
                let elements = held.hold_home(number, LentVec::read(input, held)?);
                return Ok(elements.0.as_mut_slice());
            }
            return cells::referred::read_slice_numbered(
                number,
                waits,
                input,
                |input| Element::lend(input, held),
                None,
            );
        }
        Element::lend_elements_changed(input, held)
    }
}
