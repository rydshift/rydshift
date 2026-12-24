//! A run of mutable references lent to island functions that read where it lies, from two
//! threads at once and again while the island keeps a borrow of it past the call: the island
//! reads one run where the program has it, each value where the run's is, as Rust's do, and each
//! lend gives its values back from that run. Rust lends `&mut [&mut u32]` to one call at a time,
//! so only a shared run of them is lent at once. A run whose values lent to change sit beside
//! atomics is one run too, and the atomics are the program's.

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

/// How many calls of `summed_at` have begun.
static ARRIVED: AtomicUsize = AtomicUsize::new(0);

/// Where `values` lies, then where each value it refers to does.
fn values_at(values: &[&mut u32]) -> Vec<usize> {
    let each = values.iter().map(|value| &**value as *const u32 as usize);
    std::iter::once(values.as_ptr() as usize)
        .chain(each)
        .collect()
}

/// Waits until the call this one is paired with has begun too, so two threads hold their lends at
/// once: whether that call began before the wait gave up.
fn met() -> bool {
    let pair = ARRIVED.fetch_add(1, Ordering::SeqCst) / 2 * 2 + 2;
    let began = Instant::now();
    while ARRIVED.load(Ordering::SeqCst) < pair && began.elapsed() < Duration::from_secs(20) {
        thread::yield_now();
    }
    ARRIVED.load(Ordering::SeqCst) >= pair
}

/// The sum of `values` once the call it is paired with has begun too: whether it did, and where
/// the run lies.
pub fn summed_at(values: &[&mut u32]) -> (bool, u32, Vec<usize>) {
    set_aside!();
    let met = met();
    let sum = values.iter().map(|value| **value).sum();
    (met, sum, values_at(values))
}

type Counter<'run> = &'run mut (u32, &'run AtomicU32);

/// Where `counters` lies, then where each atomic its elements refer to does.
fn counters_at(counters: &[Counter<'_>]) -> Vec<usize> {
    let each = counters
        .iter()
        .map(|counter| counter.1 as *const AtomicU32 as usize);
    std::iter::once(counters.as_ptr() as usize)
        .chain(each)
        .collect()
}

/// As `summed_at`, of values beside atomics, each of which the call counts once.
pub fn counted_at(counters: &[Counter<'_>]) -> (bool, u32, Vec<usize>) {
    set_aside!();
    let met = met();
    for counter in counters {
        counter.1.fetch_add(1, Ordering::SeqCst);
    }
    let sum = counters.iter().map(|counter| counter.0).sum();
    (met, sum, counters_at(counters))
}

pub fn counted(counters: &[Counter<'_>]) -> u32 {
    set_aside!();
    counters.iter().map(|counter| counter.0).sum()
}

pub fn summed(values: &[&mut u32]) -> u32 {
    set_aside!();
    values.iter().map(|value| **value).sum()
}

type Summed = (bool, u32, Vec<usize>);

/// What two threads that lend `values` at once each read of it.
fn both_summed(values: &[&mut u32]) -> (Summed, Summed) {
    thread::scope(|scope| {
        let first = scope.spawn(|| summed_at(values));
        let second = scope.spawn(|| summed_at(values));
        (first.join().unwrap(), second.join().unwrap())
    })
}

/// What two threads that lend `counters` at once each read of it.
fn both_counted(counters: &[Counter<'_>]) -> (Summed, Summed) {
    thread::scope(|scope| {
        let first = scope.spawn(|| counted_at(counters));
        let second = scope.spawn(|| counted_at(counters));
        (first.join().unwrap(), second.join().unwrap())
    })
}

/// Values it borrows past the call that lent them.
pub struct Peek<'values> {
    values: &'values [&'values mut u32],
}

impl<'values> Peek<'values> {
    pub fn of(values: &'values [&'values mut u32]) -> Peek<'values> {
        set_aside!();
        Peek { values }
    }

    /// Whether `values` is the run the peek borrows, each value where the peek's is.
    pub fn is_at(&self, values: &[&mut u32]) -> bool {
        set_aside!();
        values_at(self.values) == values_at(values)
    }
}

#[expect(
    clippy::drop_non_drop,
    reason = "the fixture ends what the island holds at an explicit drop, where its output says it ends"
)]
pub fn main() {
    let (mut first_value, mut second_value) = (1_u32, 2_u32);
    let mut values = vec![&mut first_value, &mut second_value];
    let (first, second) = both_summed(&values);
    println!("met: {} {}", first.0, second.0);
    println!("one run: {} of {}", first.2 == second.2, first.2.len());
    println!("sums: {} {}", first.1, second.1);
    let peek = Peek::of(&values);
    println!("kept: {}", peek.is_at(&values));
    let (first, second) = both_summed(&values);
    println!(
        "while kept: {} {}",
        first.2 == second.2,
        first.0 && second.0
    );
    println!("kept still: {}", peek.is_at(&values));
    drop(peek);
    for value in values.iter_mut() {
        **value += 10;
    }
    println!("changed: {}", summed(&values));
    println!("{values:?}");
    let (first_count, second_count) = (AtomicU32::new(0), AtomicU32::new(0));
    let (mut first_counter, mut second_counter) = ((1_u32, &first_count), (2_u32, &second_count));
    let mut counters = vec![&mut first_counter, &mut second_counter];
    let (first, second) = both_counted(&counters);
    println!("counted met: {} {}", first.0, second.0);
    println!(
        "counted one run: {} of {}",
        first.2 == second.2,
        first.2.len()
    );
    println!("counted sums: {} {}", first.1, second.1);
    let counts = (
        first_count.load(Ordering::SeqCst),
        second_count.load(Ordering::SeqCst),
    );
    println!("counts: {counts:?}");
    for counter in counters.iter_mut() {
        counter.0 += 10;
    }
    println!("counted changed: {}", counted(&counters));
    println!("{counters:?}");
}
