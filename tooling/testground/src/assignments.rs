//! Covers: fixtures::drop_assignments.
//! An assignment drops the old value of the place it stores into, wherever the place is: an
//! element of an array, a vector or a slice, through a crate's `IndexMut`, a field behind an
//! index, a standard wrapper's field, a `static mut`, through a reference, a box, a `RefCell`,
//! `get_mut`, a captured variable, a local that may not hold a value yet. The new value is
//! computed first, and dropped itself when computing the place panics; a destructor that panics
//! as the old value drops leaves the new value in the place.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::hint::black_box;
use std::ops::{Index, IndexMut};

use crate::kit::Tick;

fn make(value: u8) -> Tick {
    println!("make {value}");
    Tick(value)
}

fn at(index: usize) -> usize {
    println!("index {index}");
    black_box(index)
}

struct Shelf {
    slots: Vec<Tick>,
}

impl Index<usize> for Shelf {
    type Output = Tick;

    fn index(&self, index: usize) -> &Tick {
        &self.slots[index]
    }
}

impl IndexMut<usize> for Shelf {
    fn index_mut(&mut self, index: usize) -> &mut Tick {
        println!("index_mut {index}");
        &mut self.slots[index]
    }
}

struct Holder {
    inner: Tick,
}

impl Holder {
    fn set(&mut self, value: Tick) {
        self.inner = value;
    }
}

/// A value whose destructor panics when it holds zero.
struct Fragile(u8);

impl Drop for Fragile {
    fn drop(&mut self) {
        println!("drop fragile {}", self.0);
        if self.0 == 0 {
            panic!("fragile {} dropped", self.0);
        }
    }
}

struct FragileHolder {
    inner: Fragile,
}

fn overwrite<T>(slot: &mut T, value: T) {
    *slot = value;
}

fn overwrite_tick(slot: &mut Tick, value: Tick) {
    *slot = value;
}

fn overwrite_fragile(slot: &mut Fragile, value: Fragile) {
    *slot = value;
}

fn refused(value: u8) -> Tick {
    if black_box(value) > 200 {
        panic!("refused {value}");
    }
    Tick(value)
}

fn late(assigned: bool) {
    let mut slot: Tick;
    if black_box(assigned) {
        slot = make(190);
        println!("assigned {}", slot.0);
    }
    slot = make(191);
    println!("late {}", slot.0);
}

static mut SLOT: Option<Tick> = None;

fn store_in_slice(values: &mut [Tick], index: usize, value: Tick) {
    values[index] = value;
}

fn replaced(mut array: [Tick; 2]) -> u8 {
    array[0] = Tick(9);
    array[0].0 + array[1].0
}

pub fn main() {
    println!("array {}", replaced([Tick(1), Tick(2)]));
    let mut values = vec![Tick(10), Tick(11), Tick(12)];
    values[at(1)] = make(21);
    store_in_slice(&mut values[1..], 1, make(32));
    println!("vec {} {} {}", values[0].0, values[1].0, values[2].0);
    drop(values);
    let mut grid = vec![vec![Tick(40), Tick(41)], vec![Tick(42)]];
    grid[at(0)][at(1)] = make(51);
    drop(grid);
    let mut shelf = Shelf {
        slots: vec![Tick(60), Tick(61)],
    };
    shelf[at(1)] = make(71);
    println!("shelf {}", shelf[1].0);
    drop(shelf);
    let mut holders = [Holder { inner: Tick(80) }, Holder { inner: Tick(81) }];
    holders[at(0)].inner = make(90);
    drop(holders);
    let mut wrapped = Reverse(Tick(100));
    wrapped.0 = make(101);
    drop(wrapped);
    unsafe {
        SLOT = Some(make(110));
        SLOT = Some(make(111));
        SLOT = None;
    }
    let mut slot = Tick(120);
    overwrite_tick(&mut slot, make(121));
    overwrite(&mut slot, make(122));
    drop(slot);
    let mut boxed = Box::new(Tick(130));
    *boxed = make(131);
    drop(boxed);
    let cell = RefCell::new(Tick(140));
    *cell.borrow_mut() = make(141);
    drop(cell);
    let mut values = vec![Tick(150), Tick(151)];
    if let Some(second) = values.get_mut(at(1)) {
        *second = make(152);
    }
    if let Some(first) = values.first_mut() {
        *first = make(153);
    }
    drop(values);
    let mut map = HashMap::from([(1, Tick(160))]);
    if let Some(value) = map.get_mut(&1) {
        *value = make(161);
    }
    drop(map);
    let mut optional = Some(Tick(165));
    if let Some(inner) = optional.as_mut() {
        *inner = make(166);
    }
    drop(optional);
    let mut held = Tick(170);
    let mut set = |value: Tick| held = value;
    set(make(171));
    set(make(172));
    println!("held {}", held.0);
    drop(held);
    let mut holder = Holder { inner: Tick(175) };
    holder.set(make(176));
    drop(holder);
    let mut tuple = (Tick(180), Tick(181));
    let taken = tuple.0;
    tuple.0 = make(182);
    tuple.1 = make(183);
    println!("taken {} tuple {} {}", taken.0, tuple.0.0, tuple.1.0);
    drop(taken);
    drop(tuple);
    late(true);
    late(false);
    println!("end");
}

pub fn panic_case_array_index() {
    let mut values = [Tick(1), Tick(2)];
    values[at(5)] = make(3);
    println!("unreachable {}", values[0].0);
}

pub fn panic_case_vec_index() {
    let mut values = Vec::from([Tick(1)]);
    values[at(1)] = make(4);
    println!("unreachable {}", values[0].0);
}

pub fn panic_case_field_behind_index() {
    let mut holders = Vec::from([Holder { inner: Tick(5) }]);
    holders[at(3)].inner = make(6);
    println!("unreachable {}", holders[0].inner.0);
}

pub fn panic_case_value_panics() {
    let mut values = [Tick(1), Tick(2)];
    values[at(0)] = refused(201);
    println!("unreachable {}", values[0].0);
}

pub fn panic_case_destructor_in_local() {
    let mut slot = Fragile(0);
    println!("slot {}", slot.0);
    slot = Fragile(1);
    println!("unreachable {}", slot.0);
}

pub fn panic_case_destructor_in_element() {
    let mut values = Vec::from([Fragile(0), Fragile(2)]);
    values[at(0)] = Fragile(3);
    println!("unreachable {}", values[0].0);
}

pub fn panic_case_destructor_through_reference() {
    let mut slot = Fragile(0);
    overwrite_fragile(&mut slot, Fragile(4));
    println!("unreachable {}", slot.0);
}

pub fn panic_case_destructor_through_generic_reference() {
    let mut slot = Fragile(0);
    overwrite(&mut slot, Fragile(5));
    println!("unreachable {}", slot.0);
}

pub fn panic_case_destructor_in_field() {
    let mut holder = FragileHolder { inner: Fragile(0) };
    holder.inner = Fragile(6);
    println!("unreachable {}", holder.inner.0);
}

pub fn panic_case_destructor_in_box() {
    let mut boxed = Box::new(Fragile(0));
    *boxed = Fragile(7);
    println!("unreachable {}", boxed.0);
}
