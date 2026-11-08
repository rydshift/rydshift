//! A clone of a collection that panics part way drops the clones it already made, as Rust's
//! guards drop them: a vector's in order, a tuple's last first, including through a generic
//! witness, and a map's with the key it cloned for the entry that panicked first. And `to_vec`
//! clones each element, so the copy and the original are two, where a clone of a borrow is the
//! borrow. Joining drops each clone already placed in its output when a later clone panics.

use std::cell::Cell;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

static mut PANIC_ON: u32 = 0;

fn panic_on(id: u32) {
    unsafe {
        PANIC_ON = id;
    }
}

/// A value whose clone panics when its id is the one set, and that says when it is dropped.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Fragile {
    id: u32,
    copy: bool,
}

fn fragile(id: u32) -> Fragile {
    Fragile { id, copy: false }
}

impl Clone for Fragile {
    fn clone(&self) -> Fragile {
        if self.id == unsafe { PANIC_ON } {
            panic!("clone of {} panics", self.id);
        }
        Fragile {
            id: self.id,
            copy: true,
        }
    }
}

impl Drop for Fragile {
    fn drop(&mut self) {
        println!("drop {}{}", if self.copy { "copy " } else { "" }, self.id);
    }
}

#[derive(Debug, Clone)]
struct Point {
    x: i32,
}

/// A clone through a bound: of a shared borrow, the borrow itself.
fn duplicate<T: Clone>(value: &T) -> T {
    value.clone()
}

pub fn main() {
    let original = vec![vec![1, 2], vec![3]];
    let mut copied = original.to_vec();
    copied[0].push(9);
    println!("{original:?} {copied:?}");
    let points = [Point { x: 1 }, Point { x: 2 }];
    let mut moved = points.to_vec();
    moved[1].x = 7;
    println!("{points:?} {moved:?}");
    let filled = vec![fragile(4); 2];
    println!("{}", filled.len());
    let cell = Cell::new(1);
    duplicate(&&cell).set(7);
    println!("cell {}", cell.get());
    let tuple = (fragile(6), fragile(7), fragile(8));
    let copied = duplicate(&tuple);
    println!("tuple witness cloned");
    drop(copied);
    drop(tuple);
}

pub fn panic_case_vec_clone() {
    let values = vec![fragile(1), fragile(2), fragile(3)];
    panic_on(3);
    let _copy = values.clone();
}

pub fn panic_case_to_vec() {
    let values = [fragile(1), fragile(2), fragile(3)];
    panic_on(2);
    let _copy = values.to_vec();
}

pub fn panic_case_from_elem() {
    panic_on(0);
    let value = fragile(5);
    let _made = Vec::from([value.clone(), value.clone()]);
    panic_on(5);
    let _filled = vec![value; 4];
}

fn cloned<Value: Clone>(value: &Value) -> Value {
    value.clone()
}

pub fn panic_case_tuple_clone() {
    let tuple = (fragile(1), fragile(2), fragile(3));
    panic_on(3);
    let _copy = cloned(&tuple);
}

pub fn panic_case_tuple_clone_witness() {
    let tuple = (fragile(1), fragile(2), fragile(3));
    panic_on(3);
    let _copy = duplicate(&tuple);
}

pub fn panic_case_hash_map_clone() {
    let mut map = HashMap::new();
    map.insert(1, fragile(10));
    panic_on(10);
    let _copy = map.clone();
}

pub fn panic_case_btree_map_clone() {
    let map: BTreeMap<u32, Fragile> = (0..30).map(|id| (id, fragile(id + 100))).collect();
    panic_on(120);
    let _copy = map.clone();
}

pub fn panic_case_binary_heap_clone() {
    let values = BinaryHeap::from([fragile(1), fragile(2), fragile(3)]);
    panic_on(2);
    let _copy = values.clone();
}

pub fn panic_case_concat() {
    let parts = [vec![fragile(1)], vec![fragile(2), fragile(3)]];
    panic_on(3);
    let _joined = parts.concat();
}

pub fn panic_case_join() {
    let parts = [vec![fragile(1)], vec![fragile(2), fragile(3)]];
    let separator = fragile(4);
    panic_on(3);
    let _joined = parts.join(&separator);
}
