//! How an export lends a slice whose elements borrow: it reads what each element borrows, lends
//! each as `Lent` lends a parameter, and hands the function the slice of the elements it lent.

use crate::__rydshift_extern_std::ops::Deref;
use crate::__rydshift_extern_std::vec::Vec;

use super::forget::Forget;
use super::lend::Lent;
use super::{Decode, Input, Malformed};

/// What each element of a slice whose elements borrow holds, read as a slice is, with no owned
/// capacity.
pub struct HeldElements<Held>(Vec<Held>);

impl<Held: Decode> Decode for HeldElements<Held> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        // No more is set aside ahead than the bytes left could hold if an element were one byte.
        let mut held = Vec::with_capacity(length.min(input.rest().len()));
        for _ in 0..length {
            held.push(Held::decode(input)?);
        }
        Ok(HeldElements(held))
    }
}

/// The elements lent for the call, which the function borrows as a slice. Each may hold what is
/// owned, moved out of what was read, so the export lets go of them after the call without the
/// program's destructors.
pub struct LentElements<Element>(Vec<Element>);

impl<Element> LentElements<Element> {
    /// Each element lent from what `held` holds of it.
    pub fn lend<'held>(held: &'held HeldElements<Element::Held>) -> Result<Self, Malformed>
    where
        Element: Lent<'held>,
    {
        held.0
            .iter()
            .map(Element::lend)
            .collect::<Result<Vec<Element>, Malformed>>()
            .map(LentElements)
    }
}

impl<Element> Deref for LentElements<Element> {
    type Target = [Element];

    fn deref(&self) -> &[Element] {
        &self.0
    }
}

impl<Element: Forget> Forget for LentElements<Element> {
    fn forget(self) {
        self.0.forget();
    }
}
