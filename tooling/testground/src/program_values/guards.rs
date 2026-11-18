//! A type of the program's that implements the function traits held in a map's entry and in a
//! cell's guard and a lock's, and one that says when it is dropped.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Mutex;

use super::Adder;

fn entered<F: Fn(u32) -> u32>(
    steps: &mut HashMap<u32, F>,
) -> std::collections::hash_map::Entry<'_, u32, F> {
    steps.entry(1)
}

fn applied_entry<F: Fn(u32) -> u32>(entry: std::collections::hash_map::Entry<'_, u32, F>) -> u32 {
    match entry {
        std::collections::hash_map::Entry::Occupied(occupied) => occupied.get()(1),
        std::collections::hash_map::Entry::Vacant(_) => 0,
    }
}

/// Held in a map's entry, handed to generic code and given back by it.
pub fn held_in_entries() {
    let mut steps = HashMap::from([(1, Adder { step: 3, calls: 0 })]);
    println!("{}", applied_entry(steps.entry(1)));
    match entered(&mut steps) {
        std::collections::hash_map::Entry::Occupied(occupied) => {
            println!("{}", occupied.get().step)
        }
        std::collections::hash_map::Entry::Vacant(_) => println!("vacant"),
    }
    println!("{}", applied_entry(steps.entry(2)));
}

fn borrowed<F: Fn(u32) -> u32>(cell: &RefCell<F>) -> std::cell::Ref<'_, F> {
    cell.borrow()
}

fn applied_borrow<F: Fn(u32) -> u32>(step: std::cell::Ref<'_, F>) -> u32 {
    (*step)(1)
}

fn applied_lock<F: Fn(u32) -> u32>(guard: std::sync::MutexGuard<'_, F>) -> u32 {
    (*guard)(2)
}

/// Held in a cell's guard and a lock's, handed to generic code and given back by it.
pub fn held_in_guards() {
    let cell = RefCell::new(Adder { step: 4, calls: 0 });
    println!("{}", applied_borrow(cell.borrow()));
    let step = borrowed(&cell);
    println!("{}", step.step);
    drop(step);
    println!("{}", cell.borrow().step);
    let lock = Mutex::new(Adder { step: 5, calls: 0 });
    if let Ok(guard) = lock.lock() {
        println!("{}", applied_lock(guard));
    }
}

/// What says when it is dropped.
pub struct Loud {
    pub name: &'static str,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

impl FnOnce<(u32,)> for Loud {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        println!("called once {}", self.name);
        arguments.0
    }
}

impl FnMut<(u32,)> for Loud {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(1)
    }
}

impl Fn<(u32,)> for Loud {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(2)
    }
}
