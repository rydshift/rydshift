//! What the translation of each item decides, of the decisions a scope narrower than the build
//! can set: the crate's, and every item that decides otherwise.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::operator::Overflow;
use super::symbol::SymbolId;
use crate::translation::Bounds;

/// What the back end's decisions are set to, each by its key as a scope writes it, where a
/// scope sets it: the back end reads them into its own strategies once.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
#[serde(transparent)]
pub struct Chosen(BTreeMap<String, String>);

impl Chosen {
    pub fn new(chosen: impl IntoIterator<Item = (String, String)>) -> Self {
        Chosen(chosen.into_iter().collect())
    }

    /// What the decision `key` is set to, when it is set.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    /// Each decision set, by its key.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// What one item is translated with.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Decided {
    /// What integer arithmetic does on overflow: what the crate's `overflow-checks` says, or
    /// `integers`.
    pub overflow: Overflow,
    /// Whether indexing, `unwrap` and `expect` check what they reach, or take the author's word.
    pub bounds: Bounds,
    /// The back end's decisions any scope can set.
    pub chosen: Chosen,
}

/// What a crate's items are translated with.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Decisions {
    crate_wide: Decided,
    /// Each item that differs, by its symbol, in the symbols' order.
    items: Vec<(SymbolId, Decided)>,
}

impl Decisions {
    pub fn new(crate_wide: Decided, items: impl IntoIterator<Item = (SymbolId, Decided)>) -> Self {
        let mut items: Vec<_> = items.into_iter().collect();
        items.sort_by_key(|(symbol, _)| *symbol);
        Decisions { crate_wide, items }
    }

    /// What the crate's items are translated with where nothing narrower says otherwise.
    pub fn crate_wide(&self) -> &Decided {
        &self.crate_wide
    }

    /// Each item translated otherwise than the crate, with what it is translated with.
    pub fn items(&self) -> impl Iterator<Item = (SymbolId, &Decided)> {
        self.items
            .iter()
            .map(|(symbol, decided)| (*symbol, decided))
    }
}
