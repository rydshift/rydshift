//! A cell, or a value with cells in it, lent to an island function beside a value that holds it,
//! whichever is declared first: it is the one that value holds, so a write through either is seen
//! through the other.

use std::cell::{Cell, RefCell};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

#[derive(Debug)]
pub struct Counters {
    hits: Cell<u32>,
    log: RefCell<Vec<String>>,
}

#[derive(Debug)]
pub struct Pair {
    left: Cell<u8>,
    right: Cell<u8>,
}

#[derive(Debug)]
pub struct Outer {
    pair: Pair,
    name: String,
}

#[derive(Debug)]
pub struct Guarded {
    count: AtomicU32,
    lock: Mutex<Vec<u32>>,
}

pub fn hit_beside(hits: &Cell<u32>, counters: &Counters) -> bool {
    set_aside!();
    hits.set(hits.get() + 1);
    counters.hits.set(counters.hits.get() * 10);
    counters
        .log
        .borrow_mut()
        .push(format!("hits {}", hits.get()));
    std::ptr::eq(hits, &counters.hits)
}

pub fn logged_after(counters: &Counters, log: &RefCell<Vec<String>>) -> usize {
    set_aside!();
    log.borrow_mut().push(String::from("through the log"));
    counters.log.borrow().len()
}

pub fn pair_inside(pair: &Pair, outer: &Outer, left: &Cell<u8>) -> u8 {
    set_aside!();
    left.set(7);
    pair.right.set(outer.pair.left.get() + 1);
    outer.pair.left.get() + pair.right.get() + u8::try_from(outer.name.len()).unwrap_or(u8::MAX)
}

pub fn element_beside(cell: &Cell<i64>, cells: &[Cell<i64>]) -> i64 {
    set_aside!();
    cell.set(-1);
    cells.iter().map(Cell::get).sum()
}

pub fn locked_beside(lock: &Mutex<Vec<u32>>, count: &AtomicU32, guarded: &Guarded) -> usize {
    set_aside!();
    count.fetch_add(5, Ordering::SeqCst);
    if let Ok(mut held) = lock.lock() {
        held.push(guarded.count.load(Ordering::SeqCst));
    }
    guarded.lock.lock().map_or(0, |held| held.len())
}

pub fn main() {
    let counters = Counters {
        hits: Cell::new(2),
        log: RefCell::new(Vec::new()),
    };
    println!(
        "hit beside: {} {counters:?}",
        hit_beside(&counters.hits, &counters)
    );
    println!(
        "logged after: {} {counters:?}",
        logged_after(&counters, &counters.log)
    );
    let outer = Outer {
        pair: Pair {
            left: Cell::new(1),
            right: Cell::new(2),
        },
        name: String::from("outer"),
    };
    let total = pair_inside(&outer.pair, &outer, &outer.pair.left);
    println!("pair inside: {total} {outer:?}");
    let cells = vec![Cell::new(4), Cell::new(5), Cell::new(6)];
    println!(
        "element beside: {} {cells:?}",
        element_beside(&cells[1], &cells)
    );
    let guarded = Guarded {
        count: AtomicU32::new(1),
        lock: Mutex::new(vec![0]),
    };
    let held = locked_beside(&guarded.lock, &guarded.count, &guarded);
    println!("locked beside: {held} {guarded:?}");
}
