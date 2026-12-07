//! A crate whose sealed map another crate's island gives and lends, as toml's table is
//! evenframe's: its codec is written into this crate, generic over a key it orders, and holds a
//! type of another crate this one re-exports.

use std::collections::BTreeMap;

pub mod value {
    pub use fixtures_islands_hosted_base::{Stamp, Zone};
}

/// A map only this crate can build, ordered by its keys.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Map<Key, Value> {
    entries: BTreeMap<Key, Value>,
}

impl<Key: Ord, Value> Map<Key, Value> {
    pub fn new() -> Self {
        Map {
            entries: BTreeMap::new(),
        }
    }

    pub fn insert(&mut self, key: Key, value: Value) -> Option<Value> {
        self.entries.insert(key, value)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// What a map of the crate holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    Count(u64),
    Stamp(value::Stamp),
    Nested(Map<String, Entry>),
}
