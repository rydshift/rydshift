//! A crate whose sealed map another crate's island gives and lends, as toml's table is
//! evenframe's: its codec is written into this crate, generic over a key it orders, and holds a
//! type of another crate this one re-exports.

use std::collections::BTreeMap;

pub mod value {
    pub use fixtures_islands_hosted_base::{Mark, Stamp, Zone};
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

/// Maps of what it is generic over, or a value of it: every variant can be named by another crate,
/// and what some of them hold only built by this one, as geo_types' `Geometry` holds a `Polygon`.
#[derive(Debug, Clone, PartialEq)]
pub enum Group<Held> {
    One(Map<u8, Held>),
    Many(Vec<Map<u8, Held>>),
    Nested(Box<Group<Held>>),
    Held(Held),
}

/// What a measure of a type is counted in.
pub trait Measured {
    type Unit;
}

impl Measured for u16 {
    type Unit = String;
}

/// A measure, which holds an associated type of what it is generic over.
#[derive(Debug, Clone, PartialEq)]
pub struct Measure<Of: Measured> {
    pub of: Of,
    pub unit: Of::Unit,
}
