//! What a bound's `DerefMut` lends generic code to change, in a crate that reads the address of
//! what bounds lend but of no cell: a guard of a cell no borrow placed, a box and a reference, each
//! written through, and the cell holding what was written once the guard is gone.

use std::cell::RefCell;
use std::ops::DerefMut;

fn set<Target: DerefMut<Target = i32>>(target: &mut Target, value: i32) {
    **target = value;
}

fn bumped<Target: DerefMut<Target = Vec<u32>>>(target: &mut Target) -> usize {
    target.push(7);
    target.len()
}

pub fn main() {
    let cell = RefCell::new(6);
    {
        let mut guard = cell.borrow_mut();
        set(&mut guard, 8);
    }
    let mut boxed = Box::new(4);
    set(&mut boxed, 5);
    let mut referred = 6;
    let mut reference = &mut referred;
    set(&mut reference, 7);
    println!("{} {boxed} {referred}", cell.into_inner());
    let listed = RefCell::new(vec![1u32]);
    let length = bumped(&mut listed.borrow_mut());
    println!("{length} {:?}", listed.into_inner());
}
