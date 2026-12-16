//! Cells that hold references to what changes through a shared reference: a cell of a reference to
//! another cell, lent to an island function that turns the cell it refers to and points it at
//! another, and a cell of a reference to a vector's cell, read on both sides as the one cell. An
//! island function gives a cell of a reference to an atomic of its own, which the program changes
//! where the island reads it.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU32, Ordering};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: `pointer` was made from `value`, which is alive.
        let _read = unsafe { pointer.read() };
    };
}

/// Turns the cell `slot` refers to, then points it at `next`: what the cell it referred to holds.
pub fn repointed<'cell>(slot: &Cell<&'cell Cell<u32>>, next: &'cell Cell<u32>) -> u32 {
    set_aside!();
    let before = slot.get();
    before.set(before.get() + 1);
    slot.replace(next).get()
}

/// Adds `value` to the vector the slot refers to, where it refers to one: how long it is then.
pub fn added(slot: &RefCell<Option<&RefCell<Vec<u32>>>>, value: u32) -> usize {
    set_aside!();
    let held = slot.borrow();
    let Some(list) = *held else {
        return 0;
    };
    list.borrow_mut().push(value);
    list.borrow().len()
}

static TICKS: AtomicU32 = AtomicU32::new(0);

/// A cell of a reference to the island's count of ticks.
pub fn ticker() -> Cell<&'static AtomicU32> {
    set_aside!();
    Cell::new(&TICKS)
}

/// The island's count of ticks.
pub fn ticks() -> u32 {
    set_aside!();
    TICKS.load(Ordering::Relaxed)
}

pub fn main() {
    let first = Cell::new(10);
    let second = Cell::new(20);
    let slot = Cell::new(&first);
    println!("repointed: {}", repointed(&slot, &second));
    println!(
        "after: {} {} {} {}",
        first.get(),
        second.get(),
        slot.get().get(),
        std::ptr::eq(slot.get(), &second)
    );
    second.set(21);
    println!("repointed again: {}", repointed(&slot, &first));
    println!("after again: {} {}", first.get(), second.get());
    let list = RefCell::new(vec![1]);
    let holder = RefCell::new(Some(&list));
    println!("added: {}", added(&holder, 2));
    list.borrow_mut().push(3);
    println!("added again: {}", added(&holder, 4));
    println!("list: {:?}", list.borrow());
    let ticker = ticker();
    ticker.get().fetch_add(5, Ordering::Relaxed);
    println!("ticks: {} {}", ticks(), ticker.get().load(Ordering::Relaxed));
}
