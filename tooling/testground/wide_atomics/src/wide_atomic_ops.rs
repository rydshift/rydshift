//! Covers: fixtures_wide_atomics::wide_atomics.
//! Atomics of 128-bit integers, every operation wrapping past either end and following the sign,
//! threads sharing one whose additions carry into the high half; and atomics of a type
//! parameter, which generic code holds in structs, enums and associated types and hands its
//! caller's closures, bumped from threads.

use std::fmt::Debug;
use std::sync::atomic::{Atomic, AtomicI64, AtomicPrimitive, AtomicU32, Ordering};
#[cfg(target_has_atomic = "128")]
use std::sync::atomic::{AtomicI128, AtomicU128};
use std::thread;

#[cfg(target_has_atomic = "128")]
fn unsigned_operations() {
    let atomic = AtomicU128::new(u128::MAX - 1);
    println!(
        "{} {} {} {}",
        atomic.fetch_add(3, Ordering::SeqCst),
        atomic.load(Ordering::SeqCst),
        atomic.fetch_sub(2, Ordering::Relaxed),
        atomic.load(Ordering::Acquire)
    );
    println!(
        "{} {} {} {}",
        atomic.fetch_and(0xFFFF_0000_0000_0000_0000_0000_0000_FFFF, Ordering::AcqRel),
        atomic.fetch_nand(0x00FF_FF00_0000_0000_0000_0000_00FF_FF00, Ordering::Release),
        atomic.fetch_or(1, Ordering::SeqCst),
        atomic.fetch_xor(1 << 127, Ordering::SeqCst)
    );
    println!(
        "{} {} {}",
        atomic.fetch_max(u128::MAX - 7, Ordering::SeqCst),
        atomic.fetch_min(u128::from(u64::MAX), Ordering::Relaxed),
        atomic.swap(42, Ordering::SeqCst)
    );
    println!(
        "{:?} {:?}",
        atomic.compare_exchange(42, 7, Ordering::SeqCst, Ordering::Acquire),
        atomic.compare_exchange(42, 9, Ordering::AcqRel, Ordering::Relaxed)
    );
    let mut current = atomic.load(Ordering::Relaxed);
    while let Err(held) =
        atomic.compare_exchange_weak(current, current * 3, Ordering::SeqCst, Ordering::Relaxed)
    {
        current = held;
    }
    let shifted = |held: u128| if held < 1000 { Some(held << 120) } else { None };
    println!(
        "{current} {:?} {:?}",
        atomic.try_update(Ordering::SeqCst, Ordering::SeqCst, shifted),
        atomic.try_update(Ordering::AcqRel, Ordering::Acquire, shifted)
    );
    println!(
        "{} {:?}",
        atomic.update(Ordering::SeqCst, Ordering::Relaxed, |held| held >> 100),
        atomic.try_update(Ordering::Release, Ordering::Relaxed, |held| if held > 0 {
            Some(held - 1)
        } else {
            None
        })
    );
    atomic.store(u128::MAX, Ordering::Release);
    let mut owned = AtomicU128::new(5);
    *owned.get_mut() += u128::from(u64::MAX);
    println!("{atomic:?} {}", owned.into_inner());
}

#[cfg(target_has_atomic = "128")]
fn signed_operations() {
    let atomic = AtomicI128::new(-5);
    println!(
        "{} {} {} {}",
        atomic.fetch_max(-9, Ordering::SeqCst),
        atomic.fetch_max(3, Ordering::SeqCst),
        atomic.fetch_min(i128::MIN, Ordering::Relaxed),
        atomic.fetch_sub(1, Ordering::Relaxed)
    );
    println!(
        "{} {} {} {}",
        atomic.load(Ordering::Relaxed),
        atomic.fetch_add(1, Ordering::AcqRel),
        atomic.fetch_min(-1, Ordering::SeqCst),
        atomic.fetch_max(-(1 << 100), Ordering::SeqCst)
    );
    println!(
        "{} {:?}",
        atomic.fetch_xor(-1, Ordering::SeqCst),
        atomic.compare_exchange((1 << 100) - 1, 1 << 100, Ordering::SeqCst, Ordering::SeqCst)
    );
    println!(
        "{:?} {:?}",
        atomic.compare_exchange(-(1 << 100), 0, Ordering::SeqCst, Ordering::Relaxed),
        atomic.try_update(Ordering::SeqCst, Ordering::SeqCst, |held| Some(-held))
    );
    println!(
        "{:?} {atomic:?}",
        atomic.try_update(Ordering::SeqCst, Ordering::Acquire, |held| if held > 0 {
            Some(0)
        } else {
            None
        })
    );
}

#[cfg(target_has_atomic = "128")]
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
    bumped(
        &AtomicU32::new(7),
        4,
        |atomic| {
            atomic.fetch_add(3, Ordering::SeqCst);
        },
        |atomic| atomic.load(Ordering::SeqCst),
    );
    bumped(
        &AtomicI64::new(0),
        3,
        |atomic| {
            atomic.fetch_sub(2, Ordering::Relaxed);
        },
        |atomic| atomic.load(Ordering::Acquire),
    );
    let unsigned_pair = AtomicPair::Split {
        first: AtomicU32::new(10),
        second: AtomicU32::new(100),
    };
    threaded_holder::<Unsigned>(
        &Counter {
            value: AtomicU32::new(1),
        },
        &unsigned_pair,
        4,
        |atomic| {
            atomic.fetch_add(2, Ordering::Relaxed);
        },
        |atomic| atomic.load(Ordering::Acquire),
    );
    let signed_pair = AtomicPair::Split {
        first: AtomicI64::new(-10),
        second: AtomicI64::new(-100),
    };
    threaded_holder::<Signed>(
        &Counter {
            value: AtomicI64::new(-1),
        },
        &signed_pair,
        3,
        |atomic| {
            atomic.fetch_sub(3, Ordering::SeqCst);
        },
        |atomic| atomic.load(Ordering::SeqCst),
    );
}
