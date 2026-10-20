//! What the cases store: keys whose comparisons are logged, and values whose drops are.

use std::borrow::Borrow;
use std::cmp::Ordering;

use crate::comparisons::{KEY_DROP, compare, log};

/// What a search compares: a key, and the id that says which one it is. A key stored in a
/// collection lends its probe to a search.
#[derive(Clone, Copy, Debug)]
pub struct Probe {
    pub key: u32,
    pub id: u32,
}

/// The id of a probe a case searches with, which no stored key has.
pub const SEARCH: u32 = 1_000_000;

impl Probe {
    pub fn search(key: u32) -> Probe {
        Probe { key, id: SEARCH }
    }
}

impl PartialEq for Probe {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Probe {}

impl PartialOrd for Probe {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Probe {
    fn cmp(&self, other: &Self) -> Ordering {
        compare((self.key, self.id), (other.key, other.id))
    }
}

/// What a drop logs: the id of what is dropped.
#[derive(Debug)]
pub struct Mark(pub u32);

impl Drop for Mark {
    fn drop(&mut self) {
        log(KEY_DROP);
        log(self.0);
    }
}

/// What a value's mark adds to its id, so that a value's drop is told from its key's.
pub const VALUE: u32 = 500_000;

/// A stored key, compared as its probe, whose drop is logged.
#[derive(Debug)]
pub struct Key {
    pub probe: Probe,
    _mark: Mark,
}

impl Key {
    pub fn new(key: u32, id: u32) -> Key {
        Key {
            probe: Probe { key, id },
            _mark: Mark(id),
        }
    }
}

impl Clone for Key {
    fn clone(&self) -> Key {
        Key::new(self.probe.key, self.probe.id)
    }
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.probe == other.probe
    }
}

impl Eq for Key {}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        self.probe.cmp(&other.probe)
    }
}

impl Borrow<Probe> for Key {
    fn borrow(&self) -> &Probe {
        &self.probe
    }
}

/// A value, whose drop is logged with its id past `VALUE`.
#[derive(Debug)]
pub struct Value {
    pub id: u32,
    _mark: Mark,
}

impl Value {
    pub fn new(id: u32) -> Value {
        Value {
            id,
            _mark: Mark(id.saturating_add(VALUE)),
        }
    }
}

impl Clone for Value {
    fn clone(&self) -> Value {
        Value::new(self.id)
    }
}
