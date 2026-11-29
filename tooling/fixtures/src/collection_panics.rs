//! A collection panics with Rust's message where Rust's does.

use std::collections::{BTreeMap, HashMap, VecDeque};

fn sized(length: usize) -> Vec<u32> {
    (0..length).map(|index| index as u32).collect()
}

pub fn main() {
    let values = sized(3);
    println!("{:?} {:?}", values.get(5), values.first());
}

pub fn panic_case_index() {
    let values = sized(3);
    println!("{}", values[sized(5).len()]);
}

pub fn panic_case_remove() {
    let mut values = sized(2);
    values.remove(sized(4).len());
}

pub fn panic_case_insert() {
    let mut values = sized(2);
    values.insert(sized(3).len(), 9);
}

pub fn panic_case_swap_remove() {
    let mut values = sized(2);
    values.swap_remove(sized(2).len());
}

pub fn panic_case_split_off() {
    let mut values = sized(2);
    let _rest = values.split_off(sized(3).len());
}

pub fn panic_case_drain() {
    let mut values = sized(3);
    let _ = values.drain(1..sized(5).len());
}

pub fn panic_case_slice_range() {
    let values = sized(4);
    let end = sized(2).len();
    println!("{:?}", &values[3..end]);
}

pub fn panic_case_deque_index() {
    let queue: VecDeque<u32> = sized(2).into_iter().collect();
    println!("{}", queue[sized(2).len()]);
}

pub fn panic_case_map_index() {
    let mut map: HashMap<String, u32> = HashMap::new();
    map.insert("present".to_string(), 1);
    println!("{}", map["absent"]);
}

pub fn panic_case_btree_index() {
    let map: BTreeMap<u32, u32> = sized(2).into_iter().map(|key| (key, key)).collect();
    println!("{}", map[&7]);
}

pub fn panic_case_chunks_zero() {
    let values = sized(4);
    for chunk in values.chunks(sized(0).len()) {
        println!("{chunk:?}");
    }
}
