//! The sequences of the standard library beside a vector: a deque crosses as a vector of its
//! elements, front to back, then where in its buffer they begin as a `u64`; a linked list as how
//! many elements it has and those, front to back; a binary heap as the vector it is in, in the
//! order of the heap, which no comparison is made to rebuild.

use crate::__rydshift_extern_std::collections::{BinaryHeap, LinkedList};
use crate::__rydshift_extern_std::vec::Vec;

use super::cells::Walker;
use super::forget::Forget;
use super::parts::{give_elements, give_vec, take_elements, take_vec};
use super::{Decode, Encode, Give, Input, Malformed, TooLong, encode_length, encode_vector_layout};

#[cfg(rydshift_tables)]
mod deque;
#[cfg(rydshift_tables)]
pub use self::deque::{give_deque, take_deque};

pub fn take_list<Element>(
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<LinkedList<Element>, Malformed> {
    let length = input.length()?;
    take_elements(input, length, element).map(|elements| elements.into_iter().collect())
}

pub fn take_heap<Element>(
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<BinaryHeap<Element>, Malformed> {
    let elements = take_vec(input, element)?;
    // SAFETY: the other side wrote the elements in the order its heap holds them, and a heap whose
    // order is wrong gives its elements in an order of its own and nothing worse.
    Ok(unsafe { BinaryHeap::from_raw_vec(elements) })
}

pub fn give_list<Element>(
    list: LinkedList<Element>,
    output: &mut Vec<u8>,
    give: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    give_elements(list, output, give)
}

pub fn give_heap<Element>(
    heap: BinaryHeap<Element>,
    output: &mut Vec<u8>,
    give: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    give_vec(heap.into_vec(), output, give)
}

impl<Element: Encode> Encode for LinkedList<Element> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.len(), output)?;
        self.iter().try_for_each(|element| element.encode(output))
    }
}

impl<Element: Decode> Decode for LinkedList<Element> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_list(input, Element::decode)
    }
}

impl<Element: Give> Give for LinkedList<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give_list(self, output, Element::give)
    }
}

impl<Element: Forget> Forget for LinkedList<Element> {
    fn forget(self) {
        self.into_iter().for_each(Forget::forget);
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|element| walker.visit(element));
    }
}

impl<Element: Encode> Encode for BinaryHeap<Element> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.as_slice().encode(output)?;
        encode_vector_layout::<Element>(self.capacity(), output)
    }
}

impl<Element: Decode> Decode for BinaryHeap<Element> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_heap(input, Element::decode)
    }
}

impl<Element: Give> Give for BinaryHeap<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give_heap(self, output, Element::give)
    }
}

impl<Element: Forget> Forget for BinaryHeap<Element> {
    fn forget(self) {
        self.into_vec().into_iter().for_each(Forget::forget);
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|element| walker.visit(element));
    }
}
