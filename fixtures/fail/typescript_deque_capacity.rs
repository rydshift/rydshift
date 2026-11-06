//@ backend: typescript
// A deque's and a heap's capacity follow `RawVec`'s growth, which the TypeScript runtime does not
// keep yet: room asked for is granted and refused where Rust's is, and only reading the capacity
// is rejected.

use std::collections::{BinaryHeap, VecDeque};

pub fn room() -> usize {
    let mut deque: VecDeque<u8> = VecDeque::with_capacity(2);
    deque.reserve(3);
    let heap: BinaryHeap<u8> = BinaryHeap::with_capacity(1);
    deque.capacity() + heap.capacity() //~ ERROR rydshift: the TypeScript back end does not translate a deque's or a heap's capacity
    //~^ ERROR rydshift: the TypeScript back end does not translate a deque's or a heap's capacity
}
