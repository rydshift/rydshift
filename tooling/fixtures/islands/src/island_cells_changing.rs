//! Cells that hold mutable references: a `RefCell` of a reference to the program's count, lent to
//! an island function that adds to it, and one moved into a function, whose change the program
//! sees once the call is over; a lock of a reference to the program's elements, which the island
//! sorts where they are; text the island makes uppercase; a cell of a reference to the island's
//! own count, which the program adds to and the island reads; and cells of references to the
//! program's strong and weak references, which the island replaces, changes alone and upgrades.
//! A cell moved into a function whose reference refers to a pair that refers to an atomic the
//! same call lends comes back referring to the program's own atomic.

use std::cell::{Cell, RefCell};
use std::ptr;
use std::rc::{Rc, Weak};
use std::sync::Mutex;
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

/// Adds one to the pair the cell moved into the call refers to, and counts once on the atomic
/// the pair refers to: the count before.
pub fn tallied(cell: RefCell<&mut (u32, &AtomicU32)>) -> u32 {
    set_aside!();
    let mut pair = cell.borrow_mut();
    pair.0 += 1;
    pair.1.fetch_add(1, Ordering::SeqCst)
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

/// A level that says when it drops.
pub struct Tide(pub u32);

impl Drop for Tide {
    fn drop(&mut self) {
        println!("tide {} drops", self.0);
    }
}

/// Puts a new tide where the slot's reference refers: how many held the one it replaced.
pub fn retided(slot: &RefCell<Option<&mut Rc<Tide>>>, level: u32) -> usize {
    set_aside!();
    let mut held = slot.borrow_mut();
    let Some(shared) = held.as_mut() else {
        return 0;
    };
    let before = Rc::strong_count(shared);
    **shared = Rc::new(Tide(level));
    before
}

/// Raises the tide the cell moved into the call refers to, where nothing else holds it.
pub fn raised(cell: RefCell<&mut Rc<Tide>>) -> bool {
    set_aside!();
    let mut shared = cell.borrow_mut();
    let Some(tide) = Rc::get_mut(&mut shared) else {
        return false;
    };
    tide.0 += 1;
    true
}

/// The level of the tide the weak reference the cell refers to reaches, where it reaches one.
pub fn reached(cell: &Cell<Option<&mut Weak<Tide>>>) -> Option<u32> {
    set_aside!();
    let weak = cell.take()?;
    let level = weak.upgrade().map(|tide| tide.0);
    cell.set(Some(weak));
    level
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
    let tally = AtomicU32::new(7);
    let mut pair = (3_u32, &tally);
    println!("tallied: {}", tallied(RefCell::new(&mut pair)));
    let own = ptr::eq(pair.1, &tally);
    println!("pair: {} {} {own}", pair.0, pair.1.load(Ordering::SeqCst));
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
    println!(
        "counted again: {} {}",
        counted(&counter),
        **counter.borrow()
    );
    let mut tide = Rc::new(Tide(1));
    let watcher = Rc::clone(&tide);
    {
        let slot = RefCell::new(Some(&mut tide));
        println!("retided: {}", retided(&slot, 2));
        if let Some(held) = slot.borrow().as_ref() {
            println!("held: {} {}", held.0, Rc::strong_count(held));
        }
    }
    println!(
        "tides: {} {} {}",
        tide.0,
        Rc::strong_count(&tide),
        Rc::strong_count(&watcher)
    );
    drop(watcher);
    println!("raised: {}", raised(RefCell::new(&mut tide)));
    println!("tide after raising: {}", tide.0);
    let mut weak = Rc::downgrade(&tide);
    {
        let cell = Cell::new(Some(&mut weak));
        println!("reached: {:?}", reached(&cell));
    }
    drop(tide);
    {
        let cell = Cell::new(Some(&mut weak));
        println!("reached after dropping: {:?}", reached(&cell));
    }
}
