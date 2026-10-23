//! What the translation of each item decides, of the decisions a scope narrower than the build
//! can set: the crate's, and every item that decides otherwise.

use serde::{Deserialize, Serialize};

use super::operator::Overflow;
use super::symbol::SymbolId;
use crate::translation::{Bounds, Equality, Fieldless, Formatting, Single, Tag};

/// What one item is translated with.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Decided {
    /// What integer arithmetic does on overflow: what the crate's `overflow-checks` says, or
    /// `integers`.
    pub overflow: Overflow,
    /// Whether indexing, `unwrap` and `expect` check what they reach, or take the author's word.
    pub bounds: Bounds,
    /// How an `f32` is computed.
    pub single: Single,
    /// What `==` and `!=` compare.
    pub equality: Equality,
    /// How the values of an enum whose variants hold nothing are written.
    pub fieldless: Fieldless,
    /// The key a value of an enum carries the name of its variant under, where it is not `tag`.
    pub tag: Option<Tag>,
    /// How `format_args!` is written.
    pub formatting: Formatting,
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

    /// What `item` is translated with, or what is outside any item.
    pub fn at(&self, item: Option<SymbolId>) -> Decided {
        item.and_then(|item| {
            self.items
                .binary_search_by_key(&item, |(symbol, _)| *symbol)
                .ok()
                .and_then(|index| self.items.get(index))
        })
        .map_or_else(|| self.crate_wide.clone(), |(_, decided)| decided.clone())
    }
}
