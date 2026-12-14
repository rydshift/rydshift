//! A deque, whose buffer an island's standard library alone hands over where it begins in: where
//! the elements wrap round it is what `as_slices` shows.

use crate::__rydshift_extern_std::collections::VecDeque;
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::vec::Vec;

use super::super::cells::Walker;
use super::super::forget::Forget;
use super::super::parts::{give_elements, take_elements, take_vector_layout};
use super::super::{
    Decode, Encode, Give, Input, Malformed, TooLong, encode_length, encode_vector_layout,
};

/// What follows a deque's elements: its buffer's layout, as a vector's, and where they begin.
fn encode_buffer<Element>(
    capacity: usize,
    head: usize,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    encode_vector_layout::<Element>(capacity, output)?;
    u64::try_from(head)
        .map_err(|_| TooLong(head))?
        .encode(output)
}

pub fn take_deque<Element>(
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<VecDeque<Element>, Malformed> {
    let length = input.length()?;
    let elements = take_elements(input, length, element)?;
    let capacity = take_vector_layout::<Element>(input, length)?;
    let head = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Capacity)?;
    let mut deque = VecDeque::rydshift_headed(capacity, head).ok_or(Malformed::Capacity)?;
    deque.extend(elements);
    Ok(deque)
}

pub fn give_deque<Element>(
    deque: VecDeque<Element>,
    output: &mut Vec<u8>,
    give: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    let (capacity, head) = (deque.capacity(), deque.rydshift_head());
    give_elements(deque, output, give)?;
    encode_buffer::<Element>(capacity, head, output)
}

impl<Element: Encode> Encode for VecDeque<Element> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.len(), output)?;
        self.iter().try_for_each(|element| element.encode(output))?;
        encode_buffer::<Element>(self.capacity(), self.rydshift_head(), output)
    }
}

impl<Element: Decode> Decode for VecDeque<Element> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_deque(input, Element::decode)
    }
}

impl<Element: Give> Give for VecDeque<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give_deque(self, output, Element::give)
    }
}

impl<Element: Forget> Forget for VecDeque<Element> {
    fn forget(self) {
        self.into_iter().for_each(Forget::forget);
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|element| walker.visit(element));
    }
}
