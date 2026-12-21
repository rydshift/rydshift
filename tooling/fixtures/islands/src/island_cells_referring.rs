//! Cells that hold references to what changes through a shared reference: a cell of a reference to
//! another cell, lent to an island function that turns the cell it refers to and points it at
//! another, and a cell of a reference to a vector's cell, read on both sides as the one cell. An
//! island function gives a cell of a reference to an atomic of its own, which the program changes
//! where the island reads it. Cells of references to a value that stays in the island refer to it
//! where it is kept: read through, changed through and replaced through by the island. Cells of
//! references to the program's `Rc` and `Weak` are read by the island without counting.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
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

/// A gauge behind a raw pointer, whose values stay in the island.
pub struct Gauge {
    level: *mut u32,
    name: String,
}

impl Gauge {
    pub fn new(name: &str, level: u32) -> Gauge {
        Gauge {
            level: Box::into_raw(Box::new(level)),
            name: name.to_owned(),
        }
    }

    pub fn level(&self) -> u32 {
        // SAFETY: `new` made the box, which only `drop` frees.
        unsafe { *self.level }
    }

    pub fn raise(&mut self, by: u32) {
        // SAFETY: as in `level`.
        unsafe { *self.level += by };
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Drop for Gauge {
    fn drop(&mut self) {
        println!("drop {} at {}", self.name, self.level());
        // SAFETY: as in `level`, and nothing reads the box after this.
        drop(unsafe { Box::from_raw(self.level) });
    }
}

/// The level of the gauge the slot refers to, and the slot pointed at `next`.
pub fn gauged<'gauge>(slot: &Cell<&'gauge Gauge>, next: &'gauge Gauge) -> u32 {
    set_aside!();
    slot.replace(next).level()
}

/// Raises the gauge the slot refers to, where it refers to one, then replaces it where it is past
/// `limit`: its level then.
pub fn raised(slot: &RefCell<Option<&mut Gauge>>, by: u32, limit: u32) -> u32 {
    set_aside!();
    let mut held = slot.borrow_mut();
    let Some(gauge) = held.as_mut() else {
        return 0;
    };
    gauge.raise(by);
    if gauge.level() > limit {
        **gauge = Gauge::new("spare", 1);
    }
    gauge.level()
}

/// How many strong references the allocation the slot refers to has while the island holds one
/// more, and its text.
pub fn counted(slot: &Cell<Option<&Rc<String>>>) -> (usize, String) {
    set_aside!();
    let Some(shared) = slot.get() else {
        return (0, String::new());
    };
    let extra = Rc::clone(shared);
    (Rc::strong_count(shared), format!("{extra}!"))
}

/// The text of what the weak reference the slot refers to points to, where it lives.
pub fn upgraded(slot: &Cell<Option<&Weak<String>>>) -> Option<String> {
    set_aside!();
    let weak = slot.get()?;
    let counts = (weak.strong_count(), weak.weak_count());
    weak.upgrade()
        .map(|text| format!("{} {counts:?}", text.to_uppercase()))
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
    println!(
        "ticks: {} {}",
        ticks(),
        ticker.get().load(Ordering::Relaxed)
    );
    let low = Gauge::new("low", 3);
    let high = Gauge::new("high", 7);
    let pointed = Cell::new(&low);
    println!("gauged: {}", gauged(&pointed, &high));
    println!(
        "pointed: {} {} {}",
        pointed.get().name(),
        std::ptr::eq(pointed.get(), &high),
        std::ptr::eq(pointed.get(), &low)
    );
    let mut main_gauge = Gauge::new("main", 5);
    {
        let slot = RefCell::new(Some(&mut main_gauge));
        println!("raised: {}", raised(&slot, 2, 10));
        println!("raised again: {}", raised(&slot, 4, 10));
        if let Some(gauge) = slot.borrow_mut().as_mut() {
            gauge.raise(10);
        }
        println!("raised past: {}", raised(&slot, 0, 20));
    }
    println!("main: {} {}", main_gauge.name(), main_gauge.level());
    let text = Rc::new(String::from("shared"));
    let other = Rc::clone(&text);
    let counted_slot = Cell::new(Some(&text));
    println!("counted: {:?}", counted(&counted_slot));
    println!(
        "after: {} {}",
        Rc::strong_count(&text),
        counted_slot
            .get()
            .is_some_and(|held| Rc::ptr_eq(held, &other))
    );
    drop(other);
    println!("counted again: {:?}", counted(&counted_slot));
    let weak = Rc::downgrade(&text);
    println!("upgraded: {:?}", upgraded(&Cell::new(Some(&weak))));
    let alone = Rc::new(String::from("gone"));
    let gone = Rc::downgrade(&alone);
    drop(alone);
    println!("upgraded gone: {:?}", upgraded(&Cell::new(Some(&gone))));
    println!(
        "counts: {} {}",
        Rc::strong_count(&text),
        Rc::weak_count(&text)
    );
}
