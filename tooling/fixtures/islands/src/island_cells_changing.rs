//! Cells that hold mutable references: a `RefCell` of a reference to the program's count, lent to
//! an island function that adds to it, and one moved into a function, whose change the program
//! sees once the call is over; a lock of a reference to the program's elements, which the island
//! sorts where they are; text the island makes uppercase; and a cell of a reference to the island's
//! own count, which the program adds to and the island reads.

use std::cell::{Cell, RefCell};
use std::sync::Mutex;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: `pointer` was made from `value`, which is alive.
        let _read = unsafe { pointer.read() };
    };
}

/// Adds `amount` to the count the slot refers to, where it refers to one: the count then.
pub fn bumped(slot: &RefCell<Option<&mut u32>>, amount: u32) -> u32 {
    set_aside!();
    let mut held = slot.borrow_mut();
    let Some(count) = held.as_mut() else {
        return 0;
    };
    **count += amount;
    **count
}

/// Doubles the count the cell refers to, which the cell moved into the call holds.
pub fn doubled(cell: RefCell<&mut u32>) -> u32 {
    set_aside!();
    let mut count = cell.borrow_mut();
    **count *= 2;
    **count
}

/// Sorts the elements the lock refers to, where they are: how many there are.
pub fn sorted(lock: &Mutex<&mut [u32]>) -> usize {
    set_aside!();
    let Ok(mut elements) = lock.lock() else {
        return 0;
    };
    elements.sort_unstable();
    elements.len()
}

/// Makes the text the cell refers to uppercase, taking it out and putting it back.
pub fn shouted(cell: &Cell<Option<&mut str>>) -> bool {
    set_aside!();
    let Some(text) = cell.take() else {
        return false;
    };
    text.make_ascii_uppercase();
    cell.set(Some(text));
    true
}

/// A cell of a reference to a count of the island's own, for the rest of the run.
pub fn counter() -> RefCell<&'static mut u32> {
    set_aside!();
    RefCell::new(Box::leak(Box::new(40)))
}

/// What the island's count the cell refers to is.
pub fn counted(cell: &RefCell<&'static mut u32>) -> u32 {
    set_aside!();
    **cell.borrow()
}

pub fn main() {
    let mut count = 5;
    {
        let slot = RefCell::new(Some(&mut count));
        println!("bumped: {}", bumped(&slot, 2));
        println!("bumped again: {}", bumped(&slot, 3));
        if let Some(held) = slot.borrow_mut().as_mut() {
            **held += 100;
        }
        println!("bumped once more: {}", bumped(&slot, 1));
    }
    println!("count: {count}");
    println!("doubled: {}", doubled(RefCell::new(&mut count)));
    println!("count after doubling: {count}");
    let empty: RefCell<Option<&mut u32>> = RefCell::new(None);
    println!("bumped nothing: {}", bumped(&empty, 1));
    let mut elements = [9_u32, 3, 7, 1];
    {
        let lock = Mutex::new(&mut elements[..]);
        println!("sorted: {}", sorted(&lock));
        if let Ok(mut held) = lock.lock() {
            held[0] = 0;
        }
    }
    println!("elements: {elements:?}");
    let mut text = String::from("low tide");
    {
        let cell = Cell::new(Some(text.as_mut_str()));
        println!("shouted: {}", shouted(&cell));
    }
    println!("text: {text}");
    let counter = counter();
    **counter.borrow_mut() += 2;
    println!("counted: {}", counted(&counter));
    **counter.borrow_mut() *= 10;
    println!("counted again: {} {}", counted(&counter), **counter.borrow());
}
