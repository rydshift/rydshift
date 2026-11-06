//@ backend: typescript
// A deque's and a heap's capacity follow `RawVec`'s growth, which the TypeScript runtime does not
// keep yet.

use std::collections::{BinaryHeap, VecDeque};

pub fn room() -> usize {
    let mut deque: VecDeque<u8> = VecDeque::new();
    deque.reserve(3); //~ ERROR rydshift: the TypeScript back end does not translate a deque's or a heap's capacity
    let heap: BinaryHeap<u8> = BinaryHeap::new();
    deque.capacity() + heap.capacity() //~ ERROR rydshift: the TypeScript back end does not translate a deque's or a heap's capacity
    //~^ ERROR rydshift: the TypeScript back end does not translate a deque's or a heap's capacity
}
