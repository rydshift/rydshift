//! Runs whose elements borrow cells, and runs a cell holds, lent to island functions that read
//! where they lie: a run of atomics lent from two threads at once and again while the island
//! keeps a borrow of it past the call, a run in a cell the island keeps past the call beside the
//! run itself, and a run of mutable references in a cell each of two threads moves at once beside
//! the run, are one run where the program has it, as Rust's are, and what the cells hold goes home
//! from it. A `Cell` is not `Sync`, so Rust lends no `&Cell` from two threads.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// How many paired calls have begun.
static ARRIVED: AtomicUsize = AtomicUsize::new(0);

/// Waits until the call this one is paired with has begun too, so two threads hold their lends at
/// once: whether it began before the wait gave up.
fn met() -> bool {
    let ticket = ARRIVED.fetch_add(1, Ordering::SeqCst);
    let pair = ticket / 2 * 2 + 2;
    let began = Instant::now();
    while ARRIVED.load(Ordering::SeqCst) < pair && began.elapsed() < Duration::from_secs(20) {
        thread::yield_now();
    }
    ARRIVED.load(Ordering::SeqCst) >= pair
}

/// Where `values` lies, then where each value it refers to does.
fn values_at(values: &[&mut u32]) -> Vec<usize> {
    let each = values.iter().map(|value| &**value as *const u32 as usize);
    std::iter::once(values.as_ptr() as usize)
        .chain(each)
        .collect()
}

/// Where `counters` lies, then where each of its atomics does.
fn counters_at(counters: &[&AtomicU32]) -> Vec<usize> {
    let each = counters
        .iter()
        .map(|counter| *counter as *const AtomicU32 as usize);
    std::iter::once(counters.as_ptr() as usize)
        .chain(each)
        .collect()
}

/// Where `names` lies, then where each of its texts does.
fn names_at(names: &[&str]) -> Vec<usize> {
    let each = names.iter().map(|name| name.as_ptr() as usize);
    std::iter::once(names.as_ptr() as usize)
        .chain(each)
        .collect()
}

/// Counts each of `counters` once the call it is paired with has begun too, so two threads hold
/// their lends of it at once: whether that call began before the wait gave up, and where the run
/// lies.
pub fn counted_at(counters: &[&AtomicU32]) -> (bool, Vec<usize>) {
    set_aside!();
    let met = met();
    for counter in counters {
        counter.fetch_add(1, Ordering::SeqCst);
    }
    (met, counters_at(counters))
}

/// What two threads that lend `counters` at once each read of it.
fn both_counted(counters: &[&AtomicU32]) -> ((bool, Vec<usize>), (bool, Vec<usize>)) {
    thread::scope(|scope| {
        let first = scope.spawn(|| counted_at(counters));
        let second = scope.spawn(|| counted_at(counters));
        (first.join().unwrap(), second.join().unwrap())
    })
}

/// Whether the call it is paired with began too, whether the run the moved cell holds is the run
/// lent beside it, each value where its is, and where it lies: the cell's values go home as the
/// call ends, and those lent beside it are given back.
pub fn moved_at(cell: RefCell<&[&mut u32]>, values: &[&mut u32]) -> (bool, bool, Vec<usize>) {
    set_aside!();
    let met = met();
    let held = values_at(&cell.borrow());
    (met, held == values_at(values), held)
}

/// What two threads that each move a cell of `values` and lend it beside the cell read of it.
#[expect(
    clippy::type_complexity,
    reason = "the fixture returns what each thread read as a tuple, which it prints"
)]
fn both_moved(values: &[&mut u32]) -> ((bool, bool, Vec<usize>), (bool, bool, Vec<usize>)) {
    thread::scope(|scope| {
        let first = scope.spawn(|| moved_at(RefCell::new(values), values));
        let second = scope.spawn(|| moved_at(RefCell::new(values), values));
        (first.join().unwrap(), second.join().unwrap())
    })
}

/// Counters it borrows past the call that lent them.
pub struct Tally<'counters> {
    counters: &'counters [&'counters AtomicU32],
}

impl<'counters> Tally<'counters> {
    pub fn of(counters: &'counters [&'counters AtomicU32]) -> Tally<'counters> {
        set_aside!();
        Tally { counters }
    }

    /// Counts each of `counters`, and whether it is the run the tally borrows, each atomic where
    /// the tally's is.
    pub fn is_at(&self, counters: &[&AtomicU32]) -> bool {
        set_aside!();
        for counter in counters {
            counter.fetch_add(1, Ordering::SeqCst);
        }
        counters_at(self.counters) == counters_at(counters)
    }
}

/// A cell of names it borrows past the call that lent it.
pub struct Shelf<'names> {
    cell: &'names Cell<&'names [&'names str]>,
}

impl<'names> Shelf<'names> {
    pub fn of(cell: &'names Cell<&'names [&'names str]>) -> Shelf<'names> {
        set_aside!();
        Shelf { cell }
    }

    /// Whether `names` is the run the cell holds, and whether each of its texts lies where the
    /// cell's does.
    pub fn is_at(&self, names: &[&str]) -> (bool, Vec<bool>) {
        set_aside!();
        let (kept, lent) = (names_at(self.cell.get()), names_at(names));
        let texts = kept
            .iter()
            .zip(&lent)
            .skip(1)
            .map(|(kept, lent)| kept == lent);
        (kept.first() == lent.first(), texts.collect())
    }
}

#[expect(
    clippy::drop_non_drop,
    reason = "the fixture ends what the island holds at an explicit drop, where its output says it ends"
)]
pub fn main() {
    let (left, right) = (AtomicU32::new(10), AtomicU32::new(20));
    let counters = vec![&left, &right];
    let (first, second) = both_counted(&counters);
    println!("met: {} {}", first.0, second.0);
    println!("one run: {} of {}", first.1 == second.1, first.1.len());
    let counted = || (left.load(Ordering::SeqCst), right.load(Ordering::SeqCst));
    println!("counted: {:?}", counted());
    let tally = Tally::of(&counters);
    println!("tallied: {}", tally.is_at(&counters));
    let (first, second) = both_counted(&counters);
    println!(
        "while tallied: {} {}",
        first.1 == second.1,
        first.0 && second.0
    );
    println!("tallied still: {}", tally.is_at(&counters));
    drop(tally);
    println!("counted: {:?}", counted());

    let owned = String::from("held");
    let names = vec!["in", "", owned.as_str()];
    let cell = Cell::new(names.as_slice());
    let shelf = Shelf::of(&cell);
    println!("shelved: {:?}", shelf.is_at(&names));
    println!("shelved again: {:?}", shelf.is_at(&names));
    drop(shelf);
    println!(
        "home: {:?} {}",
        cell.get(),
        cell.get().as_ptr() == names.as_ptr()
    );

    let (mut one, mut two) = (1_u32, 2_u32);
    let values = vec![&mut one, &mut two];
    let (first, second) = both_moved(&values);
    println!("moved: {} {}", first.0 && second.0, first.1 && second.1);
    println!(
        "moved one run: {} of {}",
        first.2 == second.2,
        first.2.len()
    );
    println!("{values:?}");
}
