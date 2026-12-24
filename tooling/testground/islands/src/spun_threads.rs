//! Covers: fixtures_threads::threads_spawned, fixtures_threads::threads_shared,
//! fixtures_threads::threads_output, fixtures_threads::threads_parallelism,
//! fixtures_threads::threads_tracked.
//! Threads, which the island runs each in a worker sharing its memory: spawned, scoped, named
//! and joined, with distinct ids numbered upward, thread-locals of their own, sleeps, and one left
//! running past the call that started it; what they share (locks, atomics, channels with and
//! without room, a barrier, a condition variable, a reader-writer lock); and what they print, on
//! the process's streams behind whatever the program left of a line. A `#[track_caller]`
//! closure a thread starts with reports the standard library's line that calls it.

use std::cell::Cell;
use std::panic::Location;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

fn spawned_sum(count: u32) -> u64 {
    let handles: Vec<JoinHandle<u64>> = (1..=count)
        .map(|value| thread::spawn(move || u64::from(value) * u64::from(value)))
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .sum()
}

fn chunk_sums(values: &mut [u32], size: u32) -> Vec<u32> {
    thread::scope(|scope| {
        for chunk in values.chunks_mut(2) {
            scope.spawn(move || chunk.iter_mut().for_each(|value| *value *= 2));
        }
    });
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

fn named(name: &str) -> String {
    thread::Builder::new()
        .name(name.to_owned())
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

fn identities() -> (bool, bool, bool) {
    let caller = thread::current().id();
    let first = thread::spawn(|| thread::current().id()).join().unwrap();
    let second = thread::spawn(|| thread::current().id()).join().unwrap();
    let main_number = caller.as_u64();
    let spawned = thread::spawn(|| thread::current().id().as_u64())
        .join()
        .unwrap();
    let later = thread::spawn(|| thread::current().id().as_u64())
        .join()
        .unwrap();
    (
        first != second && first != caller && second != caller,
        main_number.get() >= 1 && main_number == thread::current().id().as_u64(),
        spawned > main_number && later > spawned,
    )
}

thread_local! {
    static COUNTED: Cell<u32> = const { Cell::new(0) };
}

fn counted_apart(count: u32) -> Vec<u32> {
    let handles: Vec<_> = (0..count)
        .map(|_| {
            thread::spawn(|| {
                for _ in 0..3 {
                    COUNTED.with(|counted| counted.set(counted.get() + 1));
                }
                COUNTED.with(Cell::get)
            })
        })
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect()
}

fn sleepers(milliseconds: u32) -> (Vec<u32>, bool) {
    let finished = Mutex::new(Vec::new());
    let start = Instant::now();
    thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(u64::from(milliseconds)));
            finished.lock().unwrap().push(2);
        });
        scope.spawn(|| finished.lock().unwrap().push(1));
    });
    (
        finished.into_inner().unwrap(),
        start.elapsed() >= Duration::from_millis(u64::from(milliseconds)),
    )
}

static BACKGROUND: Mutex<Option<JoinHandle<u32>>> = Mutex::new(None);

fn start_background(rounds: u32) {
    let handle = thread::spawn(move || {
        (0..rounds).fold(0_u32, |total, round| {
            thread::sleep(Duration::from_millis(5));
            total + round
        })
    });
    *BACKGROUND.lock().unwrap() = Some(handle);
}

fn finish_background() -> u32 {
    let handle = BACKGROUND.lock().unwrap().take();
    handle.map_or(0, |handle| handle.join().unwrap())
}

fn totals(threads: u32, rounds: u32) -> (u64, u64) {
    let locked = Arc::new(Mutex::new(0_u64));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let locked = Arc::clone(&locked);
            thread::spawn(move || {
                for _ in 0..rounds {
                    *locked.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let atomic = AtomicU64::new(0);
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                for _ in 0..rounds {
                    atomic.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    let total = *locked.lock().unwrap();
    (total, atomic.into_inner())
}

fn channels(count: u32, rounds: u32) -> (Vec<u32>, u32) {
    let (sender, receiver) = mpsc::channel();
    let producer = thread::spawn(move || {
        for value in 0..count {
            sender.send(value * value).unwrap();
        }
    });
    let received: Vec<u32> = receiver.iter().collect();
    producer.join().unwrap();
    let (to_echo, echo_receives) = mpsc::sync_channel::<u32>(0);
    let (to_caller, caller_receives) = mpsc::sync_channel::<u32>(0);
    let echo = thread::spawn(move || {
        for value in echo_receives {
            if to_caller.send(value + 1).is_err() {
                break;
            }
        }
    });
    let mut value = 0;
    for _ in 0..rounds {
        to_echo.send(value).unwrap();
        value = caller_receives.recv().unwrap() + 1;
    }
    drop(to_echo);
    echo.join().unwrap();
    (received, value)
}

fn waits(threads: u32, value: u32) -> (bool, u32, Vec<u32>) {
    let barrier = Barrier::new(threads as usize);
    let arrived = AtomicU64::new(0);
    let all_arrived = thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    arrived.fetch_add(1, Ordering::SeqCst);
                    barrier.wait();
                    arrived.load(Ordering::SeqCst)
                })
            })
            .collect();
        handles
            .into_iter()
            .all(|handle| handle.join().unwrap() == u64::from(threads))
    });
    let pair = Arc::new((Mutex::new(None), Condvar::new()));
    let waiter = {
        let pair = Arc::clone(&pair);
        thread::spawn(move || {
            let (slot, ready) = &*pair;
            let mut held = slot.lock().unwrap();
            while held.is_none() {
                held = ready.wait(held).unwrap();
            }
            held.unwrap_or(0)
        })
    };
    let (slot, ready) = &*pair;
    *slot.lock().unwrap() = Some(value);
    ready.notify_all();
    let shared = RwLock::new(0);
    *shared.write().unwrap() = value;
    let read = thread::scope(|scope| {
        let readers: Vec<_> = (0..3)
            .map(|_| scope.spawn(|| *shared.read().unwrap()))
            .collect();
        readers
            .into_iter()
            .map(|reader| reader.join().unwrap())
            .collect()
    });
    (all_arrived, waiter.join().unwrap(), read)
}

fn printed(count: u32, code: u32) {
    for index in 0..count {
        thread::spawn(move || println!("thread {index} says hello"))
            .join()
            .unwrap();
    }
    print!("the program starts a line, ");
    thread::spawn(|| {
        println!("finished by a thread");
        print!("started by a thread, ");
    })
    .join()
    .unwrap();
    println!("finished by the program");
    thread::spawn(move || eprintln!("thread warning {code}"))
        .join()
        .unwrap();
}

/// The location a tracked closure reports where a thread, spawned or scoped, calls it.
fn tracked_starts() {
    let started = thread::spawn(
        #[track_caller]
        || Location::caller().to_string(),
    );
    println!("started {:?}", started.join());
    thread::scope(|scope| {
        let scoped = scope.spawn(
            #[track_caller]
            || Location::caller().to_string(),
        );
        println!("scoped {:?}", scoped.join());
    });
}

pub fn main() {
    let mut values = vec![1, 2, 3, 4, 5, 6, 7];
    println!(
        "{} {:?} {values:?} {} {:?}",
        spawned_sum(6),
        chunk_sums(&mut values, 3),
        named("worker-7"),
        identities()
    );
    println!(
        "{:?} {:?} {:?}",
        counted_apart(4),
        sleepers(150),
        thread::available_parallelism().map(|count| count.get() > 0)
    );
    start_background(4);
    println!("background started");
    println!("{} {}", finish_background(), finish_background());
    println!(
        "{:?} {:?} {:?}",
        totals(8, 500),
        channels(6, 25),
        waits(5, 41)
    );
    printed(3, 7);
    tracked_starts();
}
