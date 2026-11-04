//@ backend: typescript

use std::collections::BinaryHeap;

pub fn guarded() {
    let mut heap = BinaryHeap::from([3_u8, 1]);
    if let Some(mut greatest) = heap.peek_mut() {
        //~^ ERROR rydshift: the TypeScript back end does not translate `BinaryHeap::peek_mut`
        *greatest = 0;
    }
}
