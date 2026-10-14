//! Durations add, subtract, scale, convert and print as Rust's do.

use std::time::Duration;

pub fn main() {
    let second = Duration::from_secs(1);
    let half = Duration::from_millis(500);
    let tiny = Duration::from_nanos(1);
    println!(
        "{:?} {:?} {:?}",
        second + half,
        second - half,
        second + tiny
    );
    println!(
        "{:?} {:?} {:?}",
        half * 3,
        second / 4,
        Duration::from_micros(1_500)
    );
    println!(
        "{:?} {:?}",
        half.checked_sub(second),
        second.checked_sub(half)
    );
    println!(
        "{:?} {:?}",
        half.saturating_sub(second),
        Duration::MAX.checked_add(tiny)
    );
    println!(
        "{} {} {} {}",
        (second + half).as_secs_f64(),
        half.as_millis(),
        half.as_micros(),
        tiny.as_nanos()
    );
    println!(
        "{} {}",
        (second + half).as_secs(),
        (second + half).subsec_millis()
    );
    println!(
        "{:?} {:?} {:?}",
        Duration::from_secs_f64(2.25),
        Duration::ZERO,
        Duration::from_secs(3_725)
    );
    println!(
        "{:.1?} {:.3?} {:>10?}|",
        half + tiny,
        Duration::from_nanos(1_234_567),
        half
    );
    println!(
        "{} {}",
        second > half,
        Duration::from_millis(1000) == second
    );
    let mut total = Duration::ZERO;
    for step in [half, half, tiny] {
        total += step;
    }
    println!("{total:?} {}", total.is_zero());
}

pub fn panic_case_subtraction_overflow() {
    let _ = Duration::from_millis(1) - Duration::from_secs(1);
}
