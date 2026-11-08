//! Pointer-sized integers stay numbers while safe and become exact bigints past that range.

use std::sync::atomic::{AtomicUsize, Ordering};

fn hash(text: &str) -> usize {
    let mut value = 0usize;
    for byte in text.bytes() {
        value = value.rotate_left(5) ^ usize::from(byte);
        value = value.wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    value
}

fn indexed(values: &[u8], index: usize) -> u8 {
    *std::ops::Index::index(values, index)
}

pub fn main() {
    for text in ["", "a", "rydshift", "FxHash-style"] {
        println!("{text:?}: {}", hash(text));
    }
    println!("{} {}", usize::MAX, isize::MIN);
    let safe = 1usize << 53;
    println!("{}", safe + 17);
    let parsed = match "9007199254740995".parse::<usize>() {
        Ok(value) => value,
        Err(error) => {
            println!("{error}");
            return;
        }
    };
    let converted = match u64::try_from(parsed) {
        Ok(value) => value,
        Err(error) => {
            println!("{error}");
            return;
        }
    };
    println!("{parsed} {converted}");
    for value in (safe - 1)..(safe + 2) {
        print!("{value} ");
    }
    println!();
    let mut text = "exact".to_owned();
    text.truncate(safe + 1);
    println!("{text}");
    let atomic = AtomicUsize::new(safe + 1);
    println!(
        "{} {}",
        atomic.fetch_add(2, Ordering::Relaxed),
        atomic.load(Ordering::Relaxed)
    );
}

pub fn panic_case_index_past_number() {
    println!("{}", indexed(&[7], (1usize << 53) + 1));
}
