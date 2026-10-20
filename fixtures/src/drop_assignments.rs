//! An assignment drops the old value of the place it stores into, wherever the place is: an
//! element of an array, a vector or a slice, an element through a crate's `IndexMut`, a field
//! behind an index, the field of a standard wrapper, a `static mut`, what a mutable reference, a
//! box or a `RefCell` leads to, a variable a closure captures, a local that may not hold a value
//! yet. The new value is computed first, and is dropped itself when computing the place panics;
//! a destructor that panics as the old value drops leaves the new value in the place.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::hint::black_box;
use std::ops::{Index, IndexMut};

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn make(value: u8) -> Noisy {
    println!("make {value}");
    Noisy(value)
}

fn at(index: usize) -> usize {
    println!("index {index}");
    black_box(index)
}

struct Shelf {
    slots: Vec<Noisy>,
}

impl Index<usize> for Shelf {
    type Output = Noisy;

    fn index(&self, index: usize) -> &Noisy {
        &self.slots[index]
    }
}

impl IndexMut<usize> for Shelf {
    fn index_mut(&mut self, index: usize) -> &mut Noisy {
        println!("index_mut {index}");
        &mut self.slots[index]
    }
}

struct Holder {
    inner: Noisy,
}

impl Holder {
    fn set(&mut self, value: Noisy) {
        self.inner = value;
    }
}

struct Halves {
    left: Noisy,
    right: Noisy,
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

fn overwrite_noisy(slot: &mut Noisy, value: Noisy) {
    *slot = value;
}

fn overwrite_fragile(slot: &mut Fragile, value: Fragile) {
    *slot = value;
}

fn refused(value: u8) -> Noisy {
    if black_box(value) > 200 {
        panic!("refused {value}");
    }
    Noisy(value)
}

/// A local that holds a value only when `assigned`, assigned again either way.
fn late(assigned: bool) {
    let mut slot: Noisy;
    if black_box(assigned) {
        slot = make(190);
        println!("assigned {}", slot.0);
    }
    slot = make(191);
    println!("late {}", slot.0);
}

static mut SLOT: Option<Noisy> = None;

fn store_in_slice(values: &mut [Noisy], index: usize, value: Noisy) {
    values[index] = value;
}

fn replaced(mut noisy: [Noisy; 2]) -> u8 {
    noisy[0] = Noisy(9);
    noisy[0].0 + noisy[1].0
}

pub fn main() {
    println!("array");
    println!("sum {}", replaced([Noisy(1), Noisy(2)]));

    println!("vec");
    let mut values = vec![Noisy(10), Noisy(11), Noisy(12)];
    values[at(1)] = make(21);
    println!("vec {} {} {}", values[0].0, values[1].0, values[2].0);

    println!("slice");
    store_in_slice(&mut values[1..], 1, make(32));
    println!("slice {}", values[2].0);
    drop(values);

    println!("nested");
    let mut grid = vec![vec![Noisy(40), Noisy(41)], vec![Noisy(42)]];
    grid[at(0)][at(1)] = make(51);
    println!("grid {}", grid[0][1].0);
    drop(grid);

    println!("index_mut");
    let mut shelf = Shelf {
        slots: vec![Noisy(60), Noisy(61)],
    };
    shelf[at(1)] = make(71);
    println!("shelf {}", shelf[1].0);
    drop(shelf);

    println!("field behind an index");
    let mut holders = [Holder { inner: Noisy(80) }, Holder { inner: Noisy(81) }];
    holders[at(0)].inner = make(90);
    println!("holders {} {}", holders[0].inner.0, holders[1].inner.0);
    drop(holders);

    println!("reverse");
    let mut wrapped = Reverse(Noisy(100));
    wrapped.0 = make(101);
    println!("wrapped {}", wrapped.0.0);
    drop(wrapped);

    println!("static");
    unsafe {
        SLOT = Some(make(110));
        SLOT = Some(make(111));
        SLOT = None;
    }

    println!("through a reference");
    let mut slot = Noisy(120);
    overwrite_noisy(&mut slot, make(121));
    overwrite(&mut slot, make(122));
    println!("slot {}", slot.0);
    drop(slot);

    println!("box");
    let mut boxed = Box::new(Noisy(130));
    *boxed = make(131);
    println!("boxed {}", boxed.0);
    drop(boxed);

    println!("ref cell");
    let cell = RefCell::new(Noisy(140));
    *cell.borrow_mut() = make(141);
    println!("cell {}", cell.borrow().0);
    drop(cell);

    println!("get_mut");
    let mut values = vec![Noisy(150), Noisy(151)];
    *values.get_mut(at(1)).unwrap() = make(152);
    if let Some(first) = values.first_mut() {
        *first = make(153);
    }
    println!("values {} {}", values[0].0, values[1].0);
    drop(values);
    let mut map = HashMap::from([(1, Noisy(160))]);
    *map.get_mut(&1).unwrap() = make(161);
    println!("map {}", map[&1].0);
    drop(map);

    println!("option");
    let mut optional = Some(Noisy(165));
    if let Some(inner) = optional.as_mut() {
        *inner = make(166);
    }
    println!("optional {}", optional.as_ref().map_or(0, |inner| inner.0));
    drop(optional);

    println!("captured");
    let mut held = Noisy(170);
    let mut set = |value: Noisy| held = value;
    set(make(171));
    set(make(172));
    println!("held {}", held.0);
    drop(held);

    println!("method");
    let mut holder = Holder { inner: Noisy(175) };
    holder.set(make(176));
    println!("holder {}", holder.inner.0);
    drop(holder);

    println!("moved out");
    let mut halves = Halves {
        left: Noisy(180),
        right: Noisy(181),
    };
    let taken = halves.left;
    halves.left = make(182);
    println!("taken {}", taken.0);
    drop(taken);
    println!("halves {} {}", halves.left.0, halves.right.0);
    drop(halves);

    println!("late");
    late(true);
    late(false);

    println!("tuple");
    let mut tuple = (Noisy(195), Noisy(196));
    tuple.1 = make(197);
    println!("tuple {} {}", tuple.0.0, tuple.1.0);
    drop(tuple);
    println!("end");
}

pub fn panic_case_index_past_the_end() {
    let mut values = [Noisy(1), Noisy(2)];
    values[at(5)] = make(3);
    println!("unreachable {}", values[0].0);
}

pub fn panic_case_vec_index_past_the_end() {
    let mut values = Vec::from([Noisy(1)]);
    values[at(1)] = make(4);
    println!("unreachable {}", values[0].0);
}

pub fn panic_case_field_behind_an_index_past_the_end() {
    let mut holders = Vec::from([Holder { inner: Noisy(5) }]);
    holders[at(3)].inner = make(6);
    println!("unreachable {}", holders[0].inner.0);
}

pub fn panic_case_value_panics() {
    let mut values = [Noisy(1), Noisy(2)];
    values[at(0)] = refused(201);
    println!("unreachable {}", values[0].0);
}

pub fn panic_case_destructor_panics_in_a_local() {
    let mut slot = Fragile(0);
    println!("slot {}", slot.0);
    slot = Fragile(1);
    println!("unreachable {}", slot.0);
}

pub fn panic_case_destructor_panics_in_an_element() {
    let mut values = Vec::from([Fragile(0), Fragile(2)]);
    values[at(0)] = Fragile(3);
    println!("unreachable {}", values[0].0);
}

pub fn panic_case_destructor_panics_through_a_reference() {
    let mut slot = Fragile(0);
    overwrite_fragile(&mut slot, Fragile(4));
    println!("unreachable {}", slot.0);
}

pub fn panic_case_destructor_panics_through_a_generic_reference() {
    let mut slot = Fragile(0);
    overwrite(&mut slot, Fragile(5));
    println!("unreachable {}", slot.0);
}

pub fn panic_case_destructor_panics_in_a_field() {
    let mut holder = FragileHolder { inner: Fragile(0) };
    holder.inner = Fragile(6);
    println!("unreachable {}", holder.inner.0);
}

pub fn panic_case_destructor_panics_in_a_box() {
    let mut boxed = Box::new(Fragile(0));
    *boxed = Fragile(7);
    println!("unreachable {}", boxed.0);
}
