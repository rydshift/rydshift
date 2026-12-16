//! The first version of a crate with island functions, which a package uses beside the second and
//! which can be published: its island functions are then in the island of the program that uses
//! it, so the program has one copy of each static here.

use std::fmt::Display;
use std::sync::atomic::{AtomicU32, Ordering};

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

static TOTAL: AtomicU32 = AtomicU32::new(0);

/// Adds `by` to a total only this version keeps, and gives the total.
pub fn counted(by: u32) -> u32 {
    set_aside!();
    TOTAL.fetch_add(by, Ordering::Relaxed) + by
}

/// Translated, and calls an island function of this crate.
pub fn announced(by: u32) -> String {
    format!("one counted {}", counted(by))
}

/// Adds one to what a cell holds, in this crate's island, and gives what it holds then.
pub fn bumped(cell: &std::cell::RefCell<u32>) -> u32 {
    set_aside!();
    *cell.borrow_mut() += 1;
    *cell.borrow()
}

/// Adds one to what a shared cell holds, and gives what it holds then and how many hold it.
pub fn counted_beside(shared: &std::rc::Rc<std::cell::RefCell<u32>>) -> (u32, usize) {
    set_aside!();
    *shared.borrow_mut() += 1;
    (*shared.borrow(), std::rc::Rc::strong_count(shared))
}

/// Gives back what it takes, and another reference made of it.
pub fn doubled(
    shared: std::rc::Rc<std::cell::RefCell<u32>>,
) -> (
    std::rc::Rc<std::cell::RefCell<u32>>,
    std::rc::Rc<std::cell::RefCell<u32>>,
) {
    set_aside!();
    let other = std::rc::Rc::clone(&shared);
    (shared, other)
}

/// What a weak reference reaches, where it still reaches anything.
pub fn upgraded(weak: &std::rc::Weak<std::cell::RefCell<u32>>) -> Option<u32> {
    set_aside!();
    weak.upgrade().map(|shared| *shared.borrow())
}

/// What two island functions of this crate read of the same static.
pub fn total() -> u32 {
    set_aside!();
    TOTAL.load(Ordering::Relaxed)
}

/// Text that crosses to the island and back.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    pub weight: Option<u64>,
}

pub fn weighed(mut label: Label) -> Label {
    set_aside!();
    label.weight = Some(label.text.len() as u64 * 100);
    label
}

/// A value whose bytes stay in the island, as it holds a pointer, and whose destructor counts.
pub struct Held {
    bytes: *const u8,
    length: usize,
}

impl Held {
    pub fn new(text: &'static str) -> Held {
        set_aside!();
        Held {
            bytes: text.as_ptr(),
            length: text.len(),
        }
    }

    pub fn last(&self) -> Option<u8> {
        set_aside!();
        let index = self.length.checked_sub(1)?;
        // SAFETY: the bytes are of a static string of this length, which is not empty.
        Some(unsafe { self.bytes.wrapping_add(index).read() })
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        set_aside!();
        TOTAL.fetch_add(1000, Ordering::Relaxed);
    }
}

/// Calls what its caller gives it from the island.
pub fn mapped(values: &[u32], change: impl Fn(u32) -> u32) -> Vec<u32> {
    set_aside!();
    values.iter().map(|value| change(*value)).collect()
}

/// Generic and translated: no part of it is the island's.
pub fn listed<Item: Display>(items: &[Item]) -> String {
    items
        .iter()
        .map(|item| format!("<{item}>"))
        .collect::<Vec<_>>()
        .join("")
}

/// Fails in the island.
pub fn refused(reason: &str) -> u32 {
    set_aside!();
    panic!("one refused: {reason}")
}
