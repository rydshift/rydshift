//! A box, a guard of a cell no borrow placed and a reference, changed through generic code a bound
//! hands their `DerefMut`, in a crate that reads the address of what a bound lends generic code,
//! and a box changed through `deref_mut` called by name.

use std::cell::RefCell;
use std::ops::DerefMut;
use std::ptr;

fn set<T: DerefMut<Target = i32>>(target: &mut T, value: i32) {
    **target = value;
}

fn dereferenced<T: DerefMut<Target = i32>>(target: &mut T) -> i32 {
    *DerefMut::deref_mut(target)
}

fn bumped<T: DerefMut<Target = Vec<u32>>>(target: &mut T) -> usize {
    target.push(7);
    target.len()
}

pub fn main() {
    let mut boxed = Box::new(4);
    let at = ptr::from_ref(&*boxed).addr();
    set(&mut boxed, 5);
    let mut referred = 6;
    let mut reference = &mut referred;
    set(&mut reference, 7);
    let guarded = RefCell::new(6);
    {
        let mut guard = guarded.borrow_mut();
        set(&mut guard, 8);
    }
    println!("{boxed} {referred} {}", guarded.into_inner());
    *DerefMut::deref_mut(&mut boxed) = 6;
    println!(
        "{} {}",
        dereferenced(&mut boxed),
        ptr::from_ref(&*boxed).addr() == at
    );
    let mut values = Box::new(vec![1u32, 2]);
    println!("{} {values:?}", bumped(&mut values));
}
