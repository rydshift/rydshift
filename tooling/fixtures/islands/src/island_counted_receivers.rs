//! Methods of an island value that take their receiver as a pointer that owns it: an island
//! function hands the program's panel a gauge of the island's, which the program puts in an `Rc`
//! another `Rc` of it shares and calls a method that takes `self: Rc<Self>`, then puts in a box
//! and calls one that takes `self: Box<Self>`. Each sees what Rust's would: the count of the
//! allocation it is called on, and the value it owns.

use std::rc::Rc;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _read = unsafe { pointer.read() };
    };
}

/// What the program reads of a gauge of the island's.
pub trait Reading {
    fn level(&self) -> u32;

    /// The level, then how many strong references there are to the allocation it is in.
    fn counted(self: Rc<Self>) -> (u32, usize);

    /// The level, taken out of its box.
    fn unboxed(self: Box<Self>) -> u32;
}

/// The island's gauge.
pub struct Gauge(u32);

impl Reading for Gauge {
    fn level(&self) -> u32 {
        self.0
    }

    fn counted(self: Rc<Self>) -> (u32, usize) {
        (self.0, Rc::strong_count(&self))
    }

    fn unboxed(self: Box<Self>) -> u32 {
        let Gauge(level) = *self;
        level
    }
}

/// What the island hands its gauges to.
pub trait Panel {
    fn shown<Value: Reading>(&mut self, value: Value) -> u32;
}

/// Hands `panel` a gauge at `level`: what the panel answers.
pub fn displayed<Shown: Panel>(panel: &mut Shown, level: u32) -> u32 {
    set_aside!();
    panel.shown(Gauge(level))
}

/// The program's panel.
struct Board {
    shown: u32,
}

impl Panel for Board {
    fn shown<Value: Reading>(&mut self, value: Value) -> u32 {
        self.shown += 1;
        let first = value.level();
        let shared = Rc::new(value);
        let kept = Rc::clone(&shared);
        let (level, count) = shared.counted();
        println!(
            "counted: {level} of {count}, then {}",
            Rc::strong_count(&kept)
        );
        let Ok(value) = Rc::try_unwrap(kept) else {
            return 0;
        };
        first + Box::new(value).unboxed()
    }
}

pub fn main() {
    let mut board = Board { shown: 0 };
    println!("displayed: {}", displayed(&mut board, 7));
    println!("displayed again: {}", displayed(&mut board, 11));
    println!("shown: {}", board.shown);
}
