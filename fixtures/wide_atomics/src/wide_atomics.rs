//! Atomics of 128-bit integers, which every Apple target has, threads sharing one, and an atomic
//! of a type parameter, which generic code holds and hands its caller's closures.

use std::fmt::Debug;
use std::sync::atomic::{Atomic, AtomicI64, AtomicPrimitive, AtomicU32, Ordering};
#[cfg(target_has_atomic = "128")]
use std::sync::atomic::{AtomicI128, AtomicU128};
use std::thread;

#[cfg(target_has_atomic = "128")]
/// Every operation of an `AtomicU128`, arithmetic wrapping past either end.
fn unsigned_operations() {
    let atomic = AtomicU128::new(u128::MAX - 1);
    println!("fetch_add {}", atomic.fetch_add(3, Ordering::SeqCst));
    println!("wrapped up {}", atomic.load(Ordering::SeqCst));
    println!("fetch_sub {}", atomic.fetch_sub(2, Ordering::Relaxed));
    println!("wrapped down {}", atomic.load(Ordering::Acquire));
    let high_and_low = 0xFFFF_0000_0000_0000_0000_0000_0000_FFFF;
    println!(
        "fetch_and {}",
        atomic.fetch_and(high_and_low, Ordering::AcqRel)
    );
    let middle = 0x00FF_FF00_0000_0000_0000_0000_00FF_FF00;
    println!(
        "fetch_nand {}",
        atomic.fetch_nand(middle, Ordering::Release)
    );
    println!("fetch_or {}", atomic.fetch_or(1, Ordering::SeqCst));
    println!("fetch_xor {}", atomic.fetch_xor(1 << 127, Ordering::SeqCst));
    println!(
        "fetch_max {}",
        atomic.fetch_max(u128::MAX - 7, Ordering::SeqCst)
    );
    println!(
        "fetch_min {}",
        atomic.fetch_min(u128::from(u64::MAX), Ordering::Relaxed)
    );
    println!("swap {}", atomic.swap(42, Ordering::SeqCst));
    println!(
        "compare_exchange {:?}",
        atomic.compare_exchange(42, 7, Ordering::SeqCst, Ordering::Acquire)
    );
    println!(
        "compare_exchange {:?}",
        atomic.compare_exchange(42, 9, Ordering::AcqRel, Ordering::Relaxed)
    );
    let mut current = atomic.load(Ordering::Relaxed);
    loop {
        match atomic.compare_exchange_weak(
            current,
            current * 3,
            Ordering::SeqCst,
            Ordering::Relaxed,
        ) {
            Ok(previous) => {
                println!("compare_exchange_weak {previous}");
                break;
            }
            Err(held) => current = held,
        }
    }
    let shifted = |held: u128| if held < 1000 { Some(held << 120) } else { None };
    println!(
        "try_update {:?}",
        atomic.try_update(Ordering::SeqCst, Ordering::SeqCst, shifted)
    );
    println!(
        "try_update {:?}",
        atomic.try_update(Ordering::AcqRel, Ordering::Acquire, shifted)
    );
    println!(
        "update {}",
        atomic.update(Ordering::SeqCst, Ordering::Relaxed, |held| held >> 100)
    );
    println!(
        "try_update {:?}",
        atomic.try_update(Ordering::Release, Ordering::Relaxed, |held| {
            if held > 0 { Some(held - 1) } else { None }
        })
    );
    atomic.store(u128::MAX, Ordering::Release);
    println!("stored {atomic:?}");
    let mut owned = AtomicU128::new(5);
    *owned.get_mut() += u128::from(u64::MAX);
    println!("into_inner {}", owned.into_inner());
}

#[cfg(target_has_atomic = "128")]
/// The operations of an `AtomicI128` whose answer follows the sign: the extremes, and wrapping
/// between `i128::MIN` and `i128::MAX`.
fn signed_operations() {
    let atomic = AtomicI128::new(-5);
    println!("fetch_max {}", atomic.fetch_max(-9, Ordering::SeqCst));
    println!("fetch_max {}", atomic.fetch_max(3, Ordering::SeqCst));
    println!(
        "fetch_min {}",
        atomic.fetch_min(i128::MIN, Ordering::Relaxed)
    );
    println!("fetch_sub {}", atomic.fetch_sub(1, Ordering::Relaxed));
    println!("wrapped down {}", atomic.load(Ordering::Relaxed));
    println!("fetch_add {}", atomic.fetch_add(1, Ordering::AcqRel));
    println!("fetch_min {}", atomic.fetch_min(-1, Ordering::SeqCst));
    println!(
        "fetch_max {}",
        atomic.fetch_max(-(1 << 100), Ordering::SeqCst)
    );
    println!("fetch_xor {}", atomic.fetch_xor(-1, Ordering::SeqCst));
    println!(
        "compare_exchange {:?}",
        atomic.compare_exchange((1 << 100) - 1, 1 << 100, Ordering::SeqCst, Ordering::SeqCst)
    );
    println!(
        "compare_exchange {:?}",
        atomic.compare_exchange(-(1 << 100), 0, Ordering::SeqCst, Ordering::Relaxed)
    );
    println!(
        "try_update {:?}",
        atomic.try_update(Ordering::SeqCst, Ordering::SeqCst, |held| Some(-held))
    );
    println!(
        "try_update {:?}",
        atomic.try_update(Ordering::SeqCst, Ordering::Acquire, |held| {
            if held > 0 { Some(0) } else { None }
        })
    );
    println!("held {atomic:?}");
}

#[cfg(target_has_atomic = "128")]
/// What `threads` threads leave an `AtomicU128` holding once each added `u64::MAX` to it `rounds`
/// times: every addition but the first carries into the high half.
fn shared_total(threads: u32, rounds: u32) -> u128 {
    let total = AtomicU128::new(0);
    let step = u128::from(u64::MAX);
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                for _ in 0..rounds {
                    total.fetch_add(step, Ordering::Relaxed);
                }
            });
        }
    });
    total.into_inner()
}

/// What `bump`, run once on each of `threads` threads, leaves `atomic` holding, as `load` reads it.
fn bumped<T: AtomicPrimitive + Debug>(
    atomic: &Atomic<T>,
    threads: u32,
    bump: impl Fn(&Atomic<T>) + Sync,
    load: impl Fn(&Atomic<T>) -> T,
) {
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| bump(atomic));
        }
    });
    println!("bumped {:?}", load(atomic));
}

struct Counter<T: AtomicPrimitive> {
    value: Atomic<T>,
}

enum AtomicPair<T: AtomicPrimitive> {
    Split { first: Atomic<T>, second: Atomic<T> },
}

trait HoldsAtomic {
    type Held: AtomicPrimitive + Debug;
}

struct Unsigned;

impl HoldsAtomic for Unsigned {
    type Held = u32;
}

struct Signed;

impl HoldsAtomic for Signed {
    type Held = i64;
}

fn threaded_holder<Holder: HoldsAtomic>(
    counter: &Counter<Holder::Held>,
    pair: &AtomicPair<Holder::Held>,
    threads: u32,
    bump: impl Fn(&Atomic<Holder::Held>) + Sync,
    load: impl Fn(&Atomic<Holder::Held>) -> Holder::Held,
) {
    let AtomicPair::Split { first, second } = pair;
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                bump(&counter.value);
                bump(first);
                bump(second);
            });
        }
    });
    println!(
        "holder {:?} {:?} {:?}",
        load(&counter.value),
        load(first),
        load(second)
    );
}

/// What only a target with atomics of 128 bits has, which Rust offers nowhere else.
#[cfg(target_has_atomic = "128")]
fn wide_operations() {
    unsigned_operations();
    signed_operations();
    println!("shared total {}", shared_total(8, 2000));
}

pub fn main() {
    #[cfg(target_has_atomic = "128")]
    wide_operations();
    let counter = AtomicU32::new(7);
    bumped(
        &counter,
        4,
        |atomic| {
            atomic.fetch_add(3, Ordering::SeqCst);
        },
        |atomic| atomic.load(Ordering::SeqCst),
    );
    let lowest = AtomicI64::new(0);
    bumped(
        &lowest,
        3,
        |atomic| {
            atomic.fetch_sub(2, Ordering::Relaxed);
        },
        |atomic| atomic.load(Ordering::Acquire),
    );
    let unsigned_counter = Counter {
        value: AtomicU32::new(1),
    };
    let unsigned_pair = AtomicPair::Split {
        first: AtomicU32::new(10),
        second: AtomicU32::new(100),
    };
    threaded_holder::<Unsigned>(
        &unsigned_counter,
        &unsigned_pair,
        4,
        |atomic| {
            atomic.fetch_add(2, Ordering::Relaxed);
        },
        |atomic| atomic.load(Ordering::Acquire),
    );
    let signed_counter = Counter {
        value: AtomicI64::new(-1),
    };
    let signed_pair = AtomicPair::Split {
        first: AtomicI64::new(-10),
        second: AtomicI64::new(-100),
    };
    threaded_holder::<Signed>(
        &signed_counter,
        &signed_pair,
        3,
        |atomic| {
            atomic.fetch_sub(3, Ordering::SeqCst);
        },
        |atomic| atomic.load(Ordering::SeqCst),
    );
}
