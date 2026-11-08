//! A dependency with functions set aside for an island. A package that reaches them compiles
//! them into its own island, which is the program's: there is one copy of their statics.

use std::sync::atomic::{AtomicU32, Ordering};

/// Asks for a layout, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::mem::size_of::<u8>();
    };
}

static TOTAL: AtomicU32 = AtomicU32::new(0);

/// A dependency-owned value whose bytes cross into the program's island.
pub struct Parcel {
    pub count: u32,
    pub label: String,
}

/// Adds `value` to a total the island keeps, and gives the total.
pub fn tally(value: u32) -> u32 {
    set_aside!();
    TOTAL.fetch_add(value, Ordering::Relaxed) + value
}

pub fn checksum(bytes: &[u8]) -> u64 {
    set_aside!();
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Changes a dependency-owned value in the island and gives it back.
pub fn update(mut parcel: Parcel) -> Parcel {
    set_aside!();
    parcel.count += 1;
    parcel.label.push('!');
    parcel
}

/// Translated, since nothing in it needs an island.
pub fn label(value: u32) -> String {
    format!("total {value}")
}
