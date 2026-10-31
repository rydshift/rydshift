//! The witnesses of the standard library's `FromIterator` of the collections of
//! `std::collections`: the runtime's, at what a call that collects into one builds it with, which
//! the proof carries: the impls its keys or elements are ordered or hashed by, and the layout a
//! tree sorts by or a hash table grows by, as types.

use rydshift_ir::call::Proof;
use rydshift_ir::layout::ArgumentLayout;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// A table of hashes, by where its state is among its type's arguments.
#[derive(Clone, Copy)]
pub(super) enum Table {
    Set,
    Map,
}

impl SwiftCodegen<'_> {
    /// The witness of `FromIterator` of `collection`, a map or a set of a tree whose type's
    /// arguments are `parts`.
    pub(super) fn tree_from_iterator(
        &self,
        collection: &Type,
        parts: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(key) = parts.first() else {
            self.error(span, "rydshift: a collection without its parameters");
            return None;
        };
        let witnesses = vec![
            self.nested_witness(proof, StdTrait::Ord, key, span)?,
            self.nested_witness(proof, StdTrait::PartialEq, key, span)?,
            self.sort_layout_kind(proof, span)?,
        ];
        Some(
            self.swift_type(collection, Some(span))?
                .member("FromIterator", witnesses),
        )
    }

    /// The witness of `FromIterator` of `collection`, a hash map or set whose type's arguments
    /// are `parts`: one whose state has a destructor is refused, as nothing drops it where making
    /// the iterator panics.
    pub(super) fn table_from_iterator(
        &self,
        table: Table,
        collection: &Type,
        parts: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let state_at = match table {
            Table::Set => 1,
            Table::Map => 2,
        };
        let (Some(key), Some(state)) = (parts.first(), parts.get(state_at)) else {
            self.error(span, "rydshift: a collection without its parameters");
            return None;
        };
        if self.has_glue(state, span)? {
            return self.unsupported(
                Some(span),
                "the standard library's `FromIterator` of a hash table whose state has a destructor handed on as a witness",
            );
        }
        let mut witnesses = Vec::new();
        for (trait_id, part) in [
            (StdTrait::Hash, key),
            (StdTrait::PartialEq, key),
            (StdTrait::Default, state),
            (StdTrait::BuildHasher, state),
        ] {
            witnesses.push(self.nested_witness(proof, trait_id, part, span)?);
        }
        witnesses.push(self.table_group_kind());
        witnesses.push(self.table_items_kind(proof, span)?);
        Some(
            self.swift_type(collection, Some(span))?
                .member("FromIterator", witnesses),
        )
    }

    /// The runtime's type of the layout a tree that `proof` builds sorts by: its size, written
    /// bit by bit, and whether it is `Copy` and `Freeze`.
    fn sort_layout_kind(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let missing = "rydshift: a tree built without the layout it sorts by";
        let Some(site) = proof.layouts else {
            self.error(span, missing);
            return None;
        };
        let Some(handed) = self
            .context
            .krate
            .layouts_of(site.krate)
            .and_then(|layouts| layouts.site(site.index))
        else {
            self.error(span, "rydshift: a site of layouts its crate does not have");
            return None;
        };
        let layout = match handed.first() {
            Some(ArgumentLayout::Known(layout)) => layout,
            Some(ArgumentLayout::Need(_)) => {
                return self.unsupported(
                    Some(span),
                    "a tree made in generic code, which is handed the layout it sorts by",
                );
            }
            Some(ArgumentLayout::Unknown) | None => {
                self.error(span, missing);
                return None;
            }
        };
        let kind = |name: &str, arguments: Vec<SwiftType>| {
            runtime_type(Runtime::SortLayout, Vec::new()).member(name, arguments)
        };
        let flag = |set: bool| kind(if set { "Yes" } else { "No" }, Vec::new());
        let size = (0..u64::BITS)
            .rev()
            .filter_map(|shift| layout.size.checked_shr(shift))
            .skip_while(|rest| *rest == 0)
            .fold(kind("Zero", Vec::new()), |half, rest| {
                let bit = if rest & 1 == 1 {
                    "TwicePlusOne"
                } else {
                    "Twice"
                };
                kind(bit, vec![half])
            });
        Some(kind(
            "Of",
            vec![size, flag(layout.copy), flag(layout.freeze)],
        ))
    }
}
