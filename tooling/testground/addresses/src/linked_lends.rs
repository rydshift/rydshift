//! The addresses of what a linked list, a binary heap and a hash map lend, shared, changed and
//! through a guard: each lies where every other reference to it says.

use std::collections::{BinaryHeap, HashMap, LinkedList};

fn address<T>(place: &T) -> usize {
    std::ptr::from_ref(place).addr()
}

pub fn main() {
    let mut list = LinkedList::from([1u32, 2, 3]);
    let front = list.front().map(address);
    let walked: Vec<usize> = list.iter().map(address).collect();
    let changed = list.back_mut().map(|last| {
        *last += 1;
        address(last)
    });
    println!(
        "list {} {} {list:?}",
        front == walked.first().copied(),
        changed == walked.last().copied(),
    );
    let mut heap = BinaryHeap::from([4u32, 9, 2]);
    let greatest = heap.peek().map(address);
    let each: Vec<usize> = heap.iter().map(address).collect();
    let guarded = heap.peek_mut().map(|mut held| {
        *held -= 1;
        address(&*held)
    });
    println!(
        "heap {} {} {} {:?}",
        greatest == each.first().copied(),
        guarded == greatest,
        each[1] - each[0],
        heap.peek(),
    );
    let mut map = HashMap::from([(1u8, 5u32)]);
    let got = map.get(&1).map(address);
    let changing = map.get_mut(&1).map(|value| address(value));
    let each = map.iter_mut().map(|(_, value)| address(value)).next();
    println!("mutable {} {}", got == changing, got == each);
}
