//! Slices lent to an island function, whose elements are each lent as their type is.

use crate::__rydshift_extern_core::slice;
use crate::__rydshift_extern_std::vec::Vec;

use super::super::allocations::Placement;
use super::super::cells::{self, Reading, Walker};
use super::super::forget::Forget;
use super::super::input::RunLength;
use super::super::lent_values;
use super::super::parts::take_elements;
use super::super::{Give, Input, Malformed, TooLong, encode_length};
use super::adopting::{Adopting, Kept};
use super::rows::{self, Access, Lending, Parting, Sharing};
use super::{Changing, Held, Lent};

/// Elements as a borrow of a slice crosses: no room beyond them, and no layout.
pub(super) struct LentVec<Element>(pub(super) Vec<Element>);

impl Held {
    /// Holds elements as `hold_shared` holds a value, the first `plain` of which hold no cell.
    pub(super) fn hold_elements<'held, Element: Forget + 'held>(
        &'held self,
        elements: Vec<Element>,
        reading: Reading,
        plain: usize,
        placement: Option<((u64, usize), Lending<'_>)>,
    ) -> Result<&'held [Element], Malformed> {
        let (numbers, lent) = reading.found::<Element>()?;
        if let Some(lent) = lent {
            let length = elements.len();
            cells::discard(elements);
            // SAFETY: the elements are of a slice lent already, where the first with a cell in it
            // is the one found, and the loan of its cells holds them all.
            return Ok(unsafe { slice::from_raw_parts(lent.sub(plain), length) });
        }
        let length = elements.len();
        let filled = match placement {
            Some((at, lending)) => rows::fill(at, elements, length, &lending, Parting::EACH)?,
            None => Err(elements),
        };
        let elements = match filled {
            // SAFETY: each slot of the run holds an element for as long as the holder holds it.
            Ok(run) => unsafe { slice::from_raw_parts(self.hold(run).at.cast_const(), length) },
            Err(elements) => self.hold(LentVec(elements)).0.as_slice(),
        };
        if !numbers.is_empty() {
            self.cells.borrow_mut().extend_from_slice(&numbers);
            cells::place_elements(elements, numbers);
        }
        Ok(elements)
    }

    /// How many values the holder keeps, by which what it read since borrows one of them.
    pub(super) fn kept(&self) -> usize {
        self.places.borrow().len()
    }

    /// How the holder lends elements it read since it kept `before` values, each of which crossed
    /// as `crossed` says.
    pub(super) fn lends<'bytes>(
        &self,
        before: usize,
        crossed: Vec<&'bytes [u8]>,
    ) -> Lending<'bytes> {
        Lending {
            sharing: Sharing::of(self.kept() != before, self.is_answered),
            access: Access::Shared,
            answered: self.is_answered,
            crossed,
            adopting: None,
        }
    }

    /// As `lends`, of elements lent to change.
    pub(super) fn lends_changing<'bytes>(
        &self,
        before: usize,
        crossed: Vec<&'bytes [u8]>,
    ) -> Lending<'bytes> {
        let lending = self.lends(before, crossed);
        Lending {
            access: Access::Changing,
            ..lending
        }
    }

    /// As `lends`, of elements that are no cells themselves, whose slots take over what each
    /// borrows of what the holder read, which `bounds` says (`adopting.rs`): any lend may share
    /// them then, on any thread and past any call, where the slots may take it over.
    pub(super) fn lends_adopted<'lent>(
        &'lent self,
        before: usize,
        crossed: Vec<&'lent [u8]>,
        bounds: Vec<Kept>,
    ) -> Lending<'lent> {
        let Some(adopting) = Adopting::of(self, bounds) else {
            return self.lends(before, crossed);
        };
        Lending {
            sharing: Sharing::Any,
            access: Access::Shared,
            answered: self.is_answered,
            crossed,
            adopting: Some(adopting),
        }
    }
}

/// A run of elements as it was read, where in the program's allocation it is, there how each
/// element crossed, and what the holder kept before the run and once it had read each element.
pub(super) struct Run<'bytes, Element> {
    pub(super) elements: Vec<Element>,
    pub(super) placement: Option<Placement>,
    pub(super) crossed: Vec<&'bytes [u8]>,
    pub(super) kept: Vec<Kept>,
}

impl<'held, 'bytes, Element: Lent<'held>> Run<'bytes, Element> {
    /// Reads a run, telling `each` as it has read an element.
    pub(super) fn read(
        input: &mut Input<'bytes>,
        held: &'held Held,
        mut each: impl FnMut(),
    ) -> Result<Self, Malformed> {
        let RunLength { length, placement } = input.run_length()?;
        let mut crossed = Vec::new();
        let mut kept = Vec::new();
        if placement.is_some() {
            kept.push(held.counts());
        }
        let elements = take_elements(input, length, |input| {
            let before = input.rest();
            let element = Element::lend(input, held)?;
            if placement.is_some() {
                let taken = before.len().saturating_sub(input.rest().len());
                crossed.push(before.get(..taken).unwrap_or_default());
                kept.push(held.counts());
            }
            each();
            Ok(element)
        })?;
        Ok(Run {
            elements,
            placement,
            crossed,
            kept,
        })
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

/// What the function left of a run lent to change where the program has it, moved out as each of
/// a slice's elements is.
impl<Element: Give> Give for rows::Run<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let (elements, adopted) = self.vacate();
        let given = LentVec(elements).give(output);
        adopted.let_go();
        given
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
        let read_at = lent_values::read_at(input);
        Element::lend_elements(input, held)
            .inspect(|lent| lent_values::lent_elements(read_at, lent))
    }
}

impl<'held, Element: Lent<'held> + Give + Forget> Lent<'held> for &'held mut [Element] {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        if cells::referred::in_cell() {
            let (number, waits) = cells::referred::numbered(input)?;
            if waits {
                let run = Run::read(input, held, || {})?;
                let elements = held.hold_home(number, LentVec(run.elements)).into_mut();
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
        Element::lend_elements_changed(input, held).map(Changing::into_mut)
    }
}
