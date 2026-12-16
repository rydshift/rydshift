//! A value that changes through a shared reference, lent to an island function whose frame holds
//! it where the program keeps it, while a call within lends it again inside a vector: the outer
//! call's closure, called back from within the inner one, turns it where it is, and each call sees
//! what the other did.

use std::cell::Cell;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: `pointer` was made from `value`, which is alive.
        let _read = unsafe { pointer.read() };
    };
}

/// A count that changes through a shared reference.
pub struct Dial {
    turns: Cell<u32>,
    mark: *const u8,
}

impl Dial {
    pub fn new(turns: u32) -> Dial {
        Dial {
            turns: Cell::new(turns),
            mark: b"dial".as_ptr(),
        }
    }

    pub fn turn(&self) -> u32 {
        // SAFETY: the text lives for the whole run.
        let step = u32::from(unsafe { *self.mark } == b'd');
        self.turns.set(self.turns.get() + step);
        self.turns.get()
    }
}

impl Drop for Dial {
    fn drop(&mut self) {
        println!("drop a dial of {}", self.turn());
    }
}

/// Turns each dial, calling `between` after each.
#[expect(
    clippy::ptr_arg,
    reason = "a vector lent is written as one, unlike a slice"
)]
pub fn turned_with(dials: &Vec<Dial>, mut between: impl FnMut(usize)) -> Vec<u32> {
    set_aside!();
    dials
        .iter()
        .enumerate()
        .map(|(index, dial)| {
            let turned = dial.turn();
            between(index);
            turned
        })
        .collect()
}

/// Turns `dial` once for each step, from the closure the steps' `for_each` calls, and once more.
pub fn turned_around<Steps: Iterator<Item = usize>>(dial: &Dial, steps: Steps) -> u32 {
    set_aside!();
    steps.for_each(|_| {
        dial.turn();
    });
    dial.turn()
}

/// Steps whose `for_each` turns the dials, calling back after each.
struct Around<'held> {
    dials: &'held Vec<Dial>,
}

impl Iterator for Around<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        None
    }

    fn for_each<Call: FnMut(usize)>(self, call: Call) {
        println!("turned within: {:?}", turned_with(self.dials, call));
    }
}

pub fn main() {
    let dials = vec![Dial::new(0), Dial::new(10)];
    if let Some(first) = dials.first() {
        println!(
            "turned around: {}",
            turned_around(first, Around { dials: &dials })
        );
    }
    println!(
        "turned after: {:?}",
        dials.iter().map(Dial::turn).collect::<Vec<_>>()
    );
}
