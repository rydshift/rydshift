//! The types of the island values the island hands the program in the calls it is in.

use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::vec::Vec;

use super::super::Malformed;
use super::super::kept;
use super::{VALUES, remove};

std::thread_local! {
    /// The types of the island values the island has handed the program in the calls it is
    /// in, each by the name of its island value, with where the call that handed them keeps
    /// what it keeps, innermost last.
    static TYPES: RefCell<Vec<(&'static str, u64, Option<usize>)>> = const { RefCell::new(Vec::new()) };
}

/// The types `types` binds, until it is dropped, with how many entries of copied values there were
/// as the call began.
pub struct Bound {
    types: usize,
    copied: usize,
}

impl Drop for Bound {
    fn drop(&mut self) {
        TYPES.with_borrow_mut(|types| types.truncate(self.types));
        let over = VALUES.with_borrow_mut(|values| {
            values
                .copied
                .split_off(self.copied.min(values.copied.len()))
        });
        for entry in over {
            remove(entry);
        }
    }
}

/// Binds each type of `types` to the name of its island value, for the call the binding is
/// dropped at the end of.
pub fn bind(bound: &[(&'static str, u64)]) -> Bound {
    let depth = kept::depth();
    let copied = VALUES.with_borrow(|values| values.copied.len());
    TYPES.with_borrow_mut(|types| {
        let start = types.len();
        types.extend(bound.iter().map(|(name, entry)| (*name, *entry, depth)));
        Bound {
            types: start,
            copied,
        }
    })
}

/// The type the island value called `name` stands for in the innermost call that bound one.
pub fn current(name: &str) -> Result<u64, Malformed> {
    TYPES.with_borrow(|types| {
        types
            .iter()
            .rev()
            .find(|(bound, ..)| *bound == name)
            .map(|(_, entry, _)| *entry)
            .ok_or(Malformed::IslandValue)
    })
}

/// Enters the frame of the call of a method of the island value called `name`, whose family
/// borrows for lifetimes of the call that handed the program its values: what the method keeps
/// of what it is handed may live as long as those lifetimes, so the frame of that call keeps it.
pub fn within(name: &str) -> kept::Frame {
    let depth = TYPES.with_borrow(|types| {
        types
            .iter()
            .rev()
            .find(|(bound, ..)| *bound == name)
            .and_then(|(_, _, depth)| *depth)
    });
    match depth {
        Some(depth) => kept::Frame::kept_in(depth),
        None => kept::Frame::enter(),
    }
}
