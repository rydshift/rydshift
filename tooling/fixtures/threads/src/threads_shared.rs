//! What threads share: locks, atomics, channels, barriers and condition variables, all in the
//! one memory every thread of the island has.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, Mutex, RwLock};
use std::thread;

/// A total that `threads` threads each add `rounds` ones to under a lock.
pub fn locked_total(threads: u32, rounds: u32) -> u64 {
    let total = Arc::new(Mutex::new(0_u64));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let total = Arc::clone(&total);
            thread::spawn(move || {
                for _ in 0..rounds {
                    *total.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    *total.lock().unwrap()
}

/// The same, with an atomic in place of the lock.
pub fn atomic_total(threads: u32, rounds: u32) -> u64 {
    let total = AtomicU64::new(0);
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                for _ in 0..rounds {
                    total.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    total.into_inner()
}

/// What a channel delivers from one thread that sends `count` values, in the order sent.
pub fn channel_values(count: u32) -> Vec<u32> {
    let (sender, receiver) = mpsc::channel();
    let producer = thread::spawn(move || {
        for value in 0..count {
            sender.send(value * value).unwrap();
        }
    });
    let received: Vec<u32> = receiver.iter().collect();
    producer.join().unwrap();
    received
}

/// A value passed back and forth `rounds` times through two channels with no room, each
/// side adding one: every send waits for its receive.
pub fn ping_pong(rounds: u32) -> u32 {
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
    value
}

/// Whether every one of `threads` threads passes a barrier only once all reached it.
pub fn barrier_waits(threads: u32) -> bool {
    let barrier = Barrier::new(threads as usize);
    let arrived = AtomicU64::new(0);
    thread::scope(|scope| {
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
    })
}

/// A value a thread waits for on a condition variable until another thread sets it.
pub fn condition(value: u32) -> u32 {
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
    waiter.join().unwrap()
}

/// What readers see of a value a writer changed before they read it.
pub fn read_after_write(value: u32) -> Vec<u32> {
    let shared = RwLock::new(0);
    *shared.write().unwrap() = value;
    thread::scope(|scope| {
        let readers: Vec<_> = (0..3)
            .map(|_| scope.spawn(|| *shared.read().unwrap()))
            .collect();
        readers
            .into_iter()
            .map(|reader| reader.join().unwrap())
            .collect()
    })
}

pub fn main() {
    println!("locked total {}", locked_total(8, 500));
    println!("atomic total {}", atomic_total(8, 2000));
    println!("channel values {:?}", channel_values(6));
    println!("ping pong {}", ping_pong(25));
    println!("barrier waits {}", barrier_waits(5));
    println!("condition {}", condition(41));
    println!("read after write {:?}", read_after_write(9));
}
