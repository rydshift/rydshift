//! Covers: fixtures_islands::island_shared_runs, fixtures_islands::island_shared_cell_runs,
//! fixtures_islands::island_shared_changed_runs.
//! Runs lent to island functions that read where they lie, from two threads at once and again
//! while the island keeps a borrow past the call: one run where the program has it, as Rust's,
//! whether its elements borrow text, atomics, values lent to change or both of those, or a cell
//! holds it.

use crate::aside::set_aside;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// How many paired calls have begun.
static ARRIVED: AtomicUsize = AtomicUsize::new(0);

/// Waits until the call this one is paired with has begun too: whether it did before the wait
/// gave up.
fn met() -> bool {
    let pair = ARRIVED.fetch_add(1, Ordering::SeqCst) / 2 * 2 + 2;
    let began = Instant::now();
    while ARRIVED.load(Ordering::SeqCst) < pair && began.elapsed() < Duration::from_secs(20) {
        thread::yield_now();
    }
    ARRIVED.load(Ordering::SeqCst) >= pair
}

/// Where a run lies, then where what each element refers to does.
fn at<Element>(run: &[Element], each: impl Fn(&Element) -> usize) -> Vec<usize> {
    std::iter::once(run.as_ptr() as usize)
        .chain(run.iter().map(each))
        .collect()
}

fn names_at(names: &[&str]) -> Vec<usize> {
    at(names, |name| name.as_ptr() as usize)
}

fn counters_at(counters: &[&AtomicU32]) -> Vec<usize> {
    at(counters, |counter| *counter as *const AtomicU32 as usize)
}

fn values_at(values: &[&mut u32]) -> Vec<usize> {
    at(values, |value| &**value as *const u32 as usize)
}

type Tally<'run> = &'run mut (u32, &'run AtomicU32);

fn tallies_at(tallies: &[Tally<'_>]) -> Vec<usize> {
    at(tallies, |tally| tally.1 as *const AtomicU32 as usize)
}

pub fn names_met(names: &[&str]) -> (bool, Vec<usize>) {
    set_aside!();
    (met(), names_at(names))
}

pub fn counted_met(counters: &[&AtomicU32]) -> (bool, Vec<usize>) {
    set_aside!();
    let met = met();
    for counter in counters {
        counter.fetch_add(1, Ordering::SeqCst);
    }
    (met, counters_at(counters))
}

pub fn values_met(values: &[&mut u32]) -> (bool, Vec<usize>) {
    set_aside!();
    (met(), values_at(values))
}

/// Values lent to change beside atomics, each of which the call counts once.
pub fn tallied_met(tallies: &[Tally<'_>]) -> (bool, Vec<usize>) {
    set_aside!();
    let met = met();
    for tally in tallies {
        tally.1.fetch_add(1, Ordering::SeqCst);
    }
    (met, tallies_at(tallies))
}

/// Whether the call it is paired with began and the run the moved cell holds is the one lent
/// beside it, and where that lies.
pub fn moved_met(cell: RefCell<&[&mut u32]>, values: &[&mut u32]) -> (bool, Vec<usize>) {
    set_aside!();
    let met = met();
    let held = values_at(&cell.borrow());
    (met && held == values_at(values), held)
}

pub fn summed(values: &[&mut u32]) -> u32 {
    set_aside!();
    values.iter().map(|value| **value).sum()
}

/// Whether both of two calls met the other, and read one run.
fn paired(first: (bool, Vec<usize>), second: (bool, Vec<usize>)) -> (bool, bool) {
    (first.0 && second.0, first.1 == second.1)
}

fn names_at_once(names: &[&str]) -> (bool, bool) {
    thread::scope(|scope| {
        let first = scope.spawn(|| names_met(names));
        let second = scope.spawn(|| names_met(names));
        paired(first.join().unwrap(), second.join().unwrap())
    })
}

fn counters_at_once(counters: &[&AtomicU32]) -> (bool, bool) {
    thread::scope(|scope| {
        let first = scope.spawn(|| counted_met(counters));
        let second = scope.spawn(|| counted_met(counters));
        paired(first.join().unwrap(), second.join().unwrap())
    })
}

fn values_at_once(values: &[&mut u32]) -> (bool, bool) {
    thread::scope(|scope| {
        let first = scope.spawn(|| values_met(values));
        let second = scope.spawn(|| values_met(values));
        paired(first.join().unwrap(), second.join().unwrap())
    })
}

fn tallies_at_once(tallies: &[Tally<'_>]) -> (bool, bool) {
    thread::scope(|scope| {
        let first = scope.spawn(|| tallied_met(tallies));
        let second = scope.spawn(|| tallied_met(tallies));
        paired(first.join().unwrap(), second.join().unwrap())
    })
}

fn moved_at_once(values: &[&mut u32]) -> (bool, bool) {
    thread::scope(|scope| {
        let first = scope.spawn(|| moved_met(RefCell::new(values), values));
        let second = scope.spawn(|| moved_met(RefCell::new(values), values));
        paired(first.join().unwrap(), second.join().unwrap())
    })
}

/// Runs it borrows past the call that lent them.
pub struct Kept<'run> {
    names: &'run [&'run str],
    counters: &'run [&'run AtomicU32],
    values: &'run [&'run mut u32],
}

impl<'run> Kept<'run> {
    pub fn of(
        names: &'run [&'run str],
        counters: &'run [&'run AtomicU32],
        values: &'run [&'run mut u32],
    ) -> Kept<'run> {
        set_aside!();
        Kept {
            names,
            counters,
            values,
        }
    }

    /// Whether each run lent is the one it borrows, where it lies.
    pub fn is_at(&self, names: &[&str], counters: &[&AtomicU32], values: &[&mut u32]) -> [bool; 3] {
        set_aside!();
        [
            names_at(self.names) == names_at(names),
            counters_at(self.counters) == counters_at(counters),
            values_at(self.values) == values_at(values),
        ]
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

    /// Whether `names` is the run the cell holds, where it lies.
    pub fn is_at(&self, names: &[&str]) -> bool {
        set_aside!();
        names_at(self.cell.get()) == names_at(names)
    }
}

#[expect(
    clippy::drop_non_drop,
    reason = "the fixture ends what the island holds at an explicit drop, where its output says it ends"
)]
pub fn main() {
    let owned = String::from("third");
    let names = vec!["first", "", owned.as_str()];
    let (left, right) = (AtomicU32::new(10), AtomicU32::new(20));
    let counters = vec![&left, &right];
    let (mut one, mut two) = (1_u32, 2_u32);
    let mut values = vec![&mut one, &mut two];
    println!("at once: {:?}", names_at_once(&names));
    println!("at once: {:?}", counters_at_once(&counters));
    println!("at once: {:?}", values_at_once(&values));
    let kept = Kept::of(&names, &counters, &values);
    println!("kept: {:?}", kept.is_at(&names, &counters, &values));
    println!("while kept: {:?}", names_at_once(&names));
    println!("while kept: {:?}", counters_at_once(&counters));
    println!("while kept: {:?}", values_at_once(&values));
    println!("kept still: {:?}", kept.is_at(&names, &counters, &values));
    drop(kept);
    for value in values.iter_mut() {
        **value += 10;
    }
    println!("changed: {}", summed(&values));
    println!("moved at once: {:?}", moved_at_once(&values));
    let counted = (left.load(Ordering::SeqCst), right.load(Ordering::SeqCst));
    println!("counted: {counted:?}");
    let (mut low, mut high) = ((1_u32, &left), (2_u32, &right));
    let tallies = vec![&mut low, &mut high];
    println!("tallied at once: {:?}", tallies_at_once(&tallies));
    println!("tallied: {tallies:?}");
    let cell = Cell::new(names.as_slice());
    let shelf = Shelf::of(&cell);
    println!("shelved: {} {}", shelf.is_at(&names), shelf.is_at(&names));
    drop(shelf);
    println!(
        "home: {:?} {}",
        cell.get(),
        cell.get().as_ptr() == names.as_ptr()
    );
    println!("{names:?} {values:?}");
}
