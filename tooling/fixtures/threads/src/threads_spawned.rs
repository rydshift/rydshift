//! Threads spawned, scoped and joined, and what each gives back.

use std::cell::Cell;
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// The sum of `1..=count`, each part from a thread of its own, joined in the order spawned.
pub fn spawned_sum(count: u32) -> u64 {
    let handles: Vec<JoinHandle<u64>> = (1..=count)
        .map(|value| thread::spawn(move || u64::from(value) * u64::from(value)))
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .sum()
}

/// The sum of each chunk of `values`, each from a scoped thread that borrows it.
pub fn chunk_sums(values: &[u32], size: u32) -> Vec<u32> {
    thread::scope(|scope| {
        let handles: Vec<_> = values
            .chunks(size as usize)
            .map(|chunk| scope.spawn(move || chunk.iter().sum::<u32>()))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect()
    })
}

/// Doubles every value in place, a scoped thread for each chunk.
pub fn double_in_place(values: &mut [u32]) {
    thread::scope(|scope| {
        for chunk in values.chunks_mut(2) {
            scope.spawn(move || chunk.iter_mut().for_each(|value| *value *= 2));
        }
    });
}

/// The name a thread is built with, as the thread sees it.
pub fn named(name: &str) -> String {
    let name = name.to_owned();
    thread::Builder::new()
        .name(name)
        .spawn(|| {
            thread::current()
                .name()
                .map(str::to_owned)
                .unwrap_or_default()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// Two threads with the id of each, which differ, and differ from the caller's.
pub fn distinct_ids() -> bool {
    let caller = thread::current().id();
    let first = thread::spawn(|| thread::current().id()).join().unwrap();
    let second = thread::spawn(|| thread::current().id()).join().unwrap();
    first != second && first != caller && second != caller
}

thread_local! {
    static COUNTED: Cell<u32> = const { Cell::new(0) };
}

/// What each of `count` threads counts in a thread-local of its own, three times each.
pub fn counted_apart(count: u32) -> Vec<u32> {
    (0..count)
        .map(|_| {
            thread::spawn(|| {
                for _ in 0..3 {
                    COUNTED.with(|counted| counted.set(counted.get() + 1));
                }
                COUNTED.with(Cell::get)
            })
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect()
}

/// The order two threads finish in when one sleeps: the one that does not sleep is first.
pub fn sleepers() -> Vec<u32> {
    let finished = Mutex::new(Vec::new());
    thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(150));
            finished.lock().unwrap().push(2);
        });
        scope.spawn(|| finished.lock().unwrap().push(1));
    });
    finished.into_inner().unwrap()
}

/// Whether a sleep lasts as long as it is asked to.
pub fn slept_long_enough(milliseconds: u32) -> bool {
    let start = Instant::now();
    thread::sleep(Duration::from_millis(u64::from(milliseconds)));
    start.elapsed() >= Duration::from_millis(u64::from(milliseconds))
}

static BACKGROUND: Mutex<Option<JoinHandle<u32>>> = Mutex::new(None);

/// Starts a thread that runs on after the call that started it returns.
pub fn start_background(rounds: u32) {
    let handle = thread::spawn(move || {
        (0..rounds).fold(0_u32, |total, round| {
            thread::sleep(Duration::from_millis(5));
            total + round
        })
    });
    *BACKGROUND.lock().unwrap() = Some(handle);
}

/// What the thread `start_background` started gave, once it ends.
pub fn finish_background() -> u32 {
    let handle = BACKGROUND.lock().unwrap().take();
    handle.map_or(0, |handle| handle.join().unwrap())
}

pub fn main() {
    println!("spawned sum {}", spawned_sum(6));
    println!("chunk sums {:?}", chunk_sums(&[1, 2, 3, 4, 5, 6, 7], 3));
    let mut values = vec![1, 2, 3, 4, 5];
    double_in_place(&mut values);
    println!("doubled {values:?}");
    println!("named {}", named("worker-7"));
    println!("distinct ids {}", distinct_ids());
    println!("counted apart {:?}", counted_apart(4));
    println!("sleepers {:?}", sleepers());
    println!("slept long enough {}", slept_long_enough(20));
    start_background(4);
    println!("background started");
    println!("background gave {}", finish_background());
    println!("nothing left in the background {}", finish_background());
}
