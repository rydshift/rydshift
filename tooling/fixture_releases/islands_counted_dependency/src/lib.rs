//! The second version of `fixtures_islands_counted_dependency`, whose island functions have the
//! first's names, whose total is a static of its own, and whose label is another type.

use std::sync::atomic::{AtomicU32, Ordering};

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

static TOTAL: AtomicU32 = AtomicU32::new(50);

/// Adds twice `by` to a total only this version keeps, and gives the total.
pub fn counted(by: u32) -> u32 {
    set_aside!();
    TOTAL.fetch_add(by * 2, Ordering::Relaxed) + by * 2
}

pub fn announced(by: u32) -> String {
    format!("two counted {}", counted(by))
}

pub fn total() -> u32 {
    set_aside!();
    TOTAL.load(Ordering::Relaxed)
}

/// A label with another field than the first version's.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    pub weights: Vec<u8>,
}

pub fn weighed(mut label: Label) -> Label {
    set_aside!();
    label
        .weights
        .push(u8::try_from(label.text.len()).unwrap_or(u8::MAX));
    label
}
