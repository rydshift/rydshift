//! `usize` past 2^53: hashed, parsed, counted to, truncated to and held in an atomic, each exact.

use std::sync::atomic::{AtomicUsize, Ordering};

fn hash(text: &str) -> usize {
    let mut value = 0usize;
    for byte in text.bytes() {
        value = value.rotate_left(5) ^ usize::from(byte);
        value = value.wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    value
}

/// Pointer-sized integers stay numbers while safe and become exact past that range.
pub(super) fn pointer_sized() {
    for text in ["", "a", "rydshift", "FxHash-style"] {
        println!("{text:?}: {}", hash(text));
    }
    let safe = 1usize << 53;
    let Ok(parsed) = "9007199254740995".parse::<usize>() else {
        return;
    };
    println!("{} {parsed} {:?}", safe + 17, u64::try_from(parsed));
    for value in (safe - 1)..(safe + 2) {
        print!("{value} ");
    }
    println!();
    let mut text = "exact".to_owned();
    text.truncate(safe + 1);
    let atomic = AtomicUsize::new(safe + 1);
    println!(
        "{text} {} {}",
        atomic.fetch_add(2, Ordering::Relaxed),
        atomic.load(Ordering::Relaxed)
    );
}
