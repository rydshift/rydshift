//! Covers: fixtures::try_reserve.
//! `try_reserve` and `try_reserve_exact` of each collection: room granted, or the error where it
//! cannot be counted or laid out; and the panics of the reservations that cannot fail.

use std::collections::TryReserveError;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

fn report(label: &str, result: Result<(), TryReserveError>) {
    match result {
        Ok(()) => println!("{label}: ok"),
        Err(error) => println!("{label}: {error} / {error:?}"),
    }
}

pub fn main() {
    let mut values: Vec<u32> = vec![1, 2, 3];
    report("vec small", values.try_reserve(10));
    println!("{}", values.capacity() >= 13);
    report("vec exact", values.try_reserve_exact(2));
    report("vec huge", values.try_reserve(usize::MAX));
    report("vec overflow bytes", values.try_reserve(usize::MAX / 2));
    let mut text = String::from("ab");
    report("string", text.try_reserve(5));
    report("string huge", text.try_reserve(usize::MAX));
    report("string exact huge", text.try_reserve_exact(usize::MAX - 1));
    let mut deque: VecDeque<u8> = VecDeque::new();
    report("deque", deque.try_reserve(4));
    report("deque huge", deque.try_reserve(usize::MAX));
    let mut map: HashMap<u8, u8> = HashMap::new();
    report("map", map.try_reserve(4));
    report("map huge", map.try_reserve(usize::MAX));
    let mut set: HashSet<u8> = HashSet::new();
    report("set huge", set.try_reserve(usize::MAX));
    let mut heap: BinaryHeap<u8> = BinaryHeap::new();
    report("heap", heap.try_reserve(3));
    report("heap exact huge", heap.try_reserve_exact(usize::MAX));
    let zero: Vec<()> = Vec::new();
    let mut zero = zero;
    report("zst", zero.try_reserve(usize::MAX));
    let error = Vec::<u64>::new().try_reserve(usize::MAX).unwrap_err();
    let cloned = error.clone();
    println!("{}", error == cloned);
}

/// hashbrown's panic where the room asked of a map cannot be counted.
pub fn panic_case_map_reserve_overflow() {
    let mut map: HashMap<u64, u64> = HashMap::new();
    map.reserve(usize::MAX / 4);
}

/// A string's room past what an `isize` holds, asked for exactly.
pub fn panic_case_string_reserve_overflow() {
    let mut text = String::new();
    text.reserve_exact(usize::MAX - 1);
}

/// A map made with room that cannot be laid out.
pub fn panic_case_map_with_capacity_overflow() {
    let map: HashMap<u64, u64> = HashMap::with_capacity(usize::MAX / 9);
    println!("{}", map.capacity());
}
