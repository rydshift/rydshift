//! Atomics reached only by translated code, and therefore only by its one thread.

use std::sync::atomic::{
    AtomicBool, AtomicI8, AtomicI16, AtomicU8, AtomicU64, AtomicUsize, Ordering,
};

static COUNTER: AtomicUsize = AtomicUsize::new(10);

#[expect(deprecated, reason = "fetch_update remains part of Rust's atomic API")]
pub fn main() {
    let byte = AtomicU8::new(u8::MAX);
    println!(
        "{} {}",
        byte.fetch_add(1, Ordering::Relaxed),
        byte.load(Ordering::Acquire)
    );
    println!(
        "{} {}",
        byte.fetch_sub(1, Ordering::SeqCst),
        byte.load(Ordering::Relaxed)
    );
    println!("{}", byte.swap(0b1010, Ordering::Release));
    println!(
        "{:?} {:?}",
        byte.compare_exchange(10, 7, Ordering::AcqRel, Ordering::Acquire),
        byte.compare_exchange_weak(10, 9, Ordering::Relaxed, Ordering::Relaxed)
    );
    println!(
        "{} {} {} {}",
        byte.fetch_and(6, Ordering::Relaxed),
        byte.fetch_or(8, Ordering::Relaxed),
        byte.fetch_xor(3, Ordering::Relaxed),
        byte.fetch_nand(15, Ordering::Relaxed)
    );

    let signed = AtomicI8::new(-5);
    println!(
        "{} {} {}",
        signed.fetch_max(-2, Ordering::Relaxed),
        signed.fetch_min(-9, Ordering::Relaxed),
        signed.load(Ordering::Relaxed)
    );
    let wide = AtomicU64::new(u64::MAX);
    println!(
        "{} {}",
        wide.fetch_add(1, Ordering::Relaxed),
        wide.load(Ordering::Relaxed)
    );

    let flag = AtomicBool::new(true);
    println!(
        "{} {} {} {} {}",
        flag.fetch_and(false, Ordering::Relaxed),
        flag.fetch_or(true, Ordering::Relaxed),
        flag.fetch_xor(true, Ordering::Relaxed),
        flag.fetch_nand(true, Ordering::Relaxed),
        flag.fetch_not(Ordering::Relaxed)
    );

    let mut updated = AtomicI16::new(4);
    println!(
        "{:?}",
        updated.fetch_update(Ordering::SeqCst, Ordering::Acquire, |value| Some(value + 2))
    );
    println!(
        "{}",
        updated.update(Ordering::Relaxed, Ordering::Relaxed, |value| value * 2)
    );
    println!(
        "{:?}",
        updated.try_update(Ordering::Release, Ordering::Relaxed, |_| None)
    );
    *updated.get_mut() = 99;
    println!("{updated:?}");
    println!("{}", updated.into_inner());

    println!(
        "{} {}",
        COUNTER.fetch_add(5, Ordering::Relaxed),
        COUNTER.load(Ordering::SeqCst)
    );
    let defaulted = AtomicU8::default();
    let converted = AtomicU8::from(12);
    println!(
        "{} {} {:?}",
        defaulted.into_inner(),
        converted.into_inner(),
        Ordering::AcqRel
    );
}

pub fn panic_case_atomic_release_load() {
    AtomicU8::new(0).load(std::hint::black_box(Ordering::Release));
}
pub fn panic_case_atomic_acqrel_load() {
    AtomicU8::new(0).load(std::hint::black_box(Ordering::AcqRel));
}
pub fn panic_case_atomic_acquire_store() {
    AtomicU8::new(0).store(1, std::hint::black_box(Ordering::Acquire));
}
pub fn panic_case_atomic_acqrel_store() {
    AtomicU8::new(0).store(1, std::hint::black_box(Ordering::AcqRel));
}
pub fn panic_case_atomic_release_failure() {
    let _ = AtomicU8::new(0).compare_exchange(
        0,
        1,
        Ordering::Relaxed,
        std::hint::black_box(Ordering::Release),
    );
}
pub fn panic_case_atomic_acqrel_failure() {
    let _ = AtomicU8::new(0).compare_exchange(
        0,
        1,
        Ordering::Relaxed,
        std::hint::black_box(Ordering::AcqRel),
    );
}
