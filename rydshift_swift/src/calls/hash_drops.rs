//! What the runtime's hash maps and sets are handed to drop what they drop inside the library,
//! as hashbrown drops it: the runtime's `EntryDrops` of a map's keys and values, or of a set's
//! elements, and the drop of a single part, a key, a value or a state.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::collections::collection_parts;
use super::hash_maps::Hashed;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Type as SwiftType};

/// The drops of what a hash table holds: a map's keys and values, or a set's elements and
/// nothing, each `None` where it has no glue.
pub(super) struct EntryGlue {
    key: SwiftType,
    value: SwiftType,
    key_drop: Option<SwiftExpression>,
    value_drop: Option<SwiftExpression>,
}

impl EntryGlue {
    /// Whether anything the table holds has glue.
    pub(super) fn drops_anything(&self) -> bool {
        self.key_drop.is_some() || self.value_drop.is_some()
    }

    /// The runtime's `EntryDrops` of them, where anything has glue: a method of the runtime's
    /// drops nothing by default.
    pub(super) fn drops(self) -> Option<SwiftExpression> {
        if !self.drops_anything() {
            return None;
        }
        Some(self.handed())
    }

    /// The runtime's `EntryDrops` of them, `nil` for a part without glue.
    pub(super) fn handed(self) -> SwiftExpression {
        let nil = || SwiftExpression::Literal(Literal::Nil);
        SwiftExpression::TypeName(Runtime::EntryDrops.ty(vec![self.key, self.value])).call_with(
            vec![
                Argument {
                    label: Some("key".to_owned()),
                    value: self.key_drop.unwrap_or_else(nil),
                },
                Argument {
                    label: Some("value".to_owned()),
                    value: self.value_drop.unwrap_or_else(nil),
                },
            ],
        )
    }
}

impl SwiftCodegen<'_> {
    /// The closure that drops a value of `ty`, or `None` within where it has no glue.
    fn glue_drop(&self, ty: &Type, span: SpanId) -> Option<Option<SwiftExpression>> {
        if !self.has_glue(ty, span)? {
            return Some(None);
        }
        self.dropping_closure(ty, span).map(Some)
    }

    /// The runtime's `EntryDrops` of a map from `key` to `value`, or `None` within where neither
    /// has glue.
    pub(crate) fn map_drops(
        &self,
        key: &Type,
        value: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        Some(
            EntryGlue {
                key: self.swift_type(key, Some(span))?,
                value: self.swift_type(value, Some(span))?,
                key_drop: self.glue_drop(key, span)?,
                value_drop: self.glue_drop(value, span)?,
            }
            .drops(),
        )
    }
}

impl Lowering<'_, '_> {
    /// The closure that drops a value of `ty`, or `None` within where it has no glue.
    pub(super) fn glue_drop(&self, ty: &Type, span: SpanId) -> Option<Option<SwiftExpression>> {
        self.module.glue_drop(ty, span)
    }

    /// The drops of what a hash table of `parts` holds: a map's key and value, the first two of
    /// its type's arguments, or a set's element, the first.
    pub(super) fn entry_glue(
        &self,
        hashed: Hashed,
        parts: &[Type],
        span: SpanId,
    ) -> Option<EntryGlue> {
        let Some(key) = parts.first() else {
            self.module.error(
                span,
                "rydshift: a hash table without the type of what it holds",
            );
            return None;
        };
        let (value, value_drop) = match hashed {
            Hashed::Map => {
                let Some(value) = parts.get(1) else {
                    self.module
                        .error(span, "rydshift: a hash map without the type of its values");
                    return None;
                };
                (self.ty(value, span)?, self.glue_drop(value, span)?)
            }
            Hashed::Set => (SwiftType::unit(), None),
        };
        Some(EntryGlue {
            key: self.ty(key, span)?,
            value,
            key_drop: self.glue_drop(key, span)?,
            value_drop,
        })
    }

    /// What a map or a set of `collection` gathered from an iterator is handed after its group,
    /// where anything it holds has glue: the drops of its entries, then its state's, which drop
    /// what it holds as a panic unwinds out of its `from_iter`.
    pub(super) fn gathered_drops(
        &self,
        hashed: Hashed,
        collection: &Type,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        let parts = collection_parts(collection);
        let entries = self.entry_glue(hashed, parts, span)?;
        let state_drop = match parts.last() {
            Some(state) => self.glue_drop(state, span)?,
            None => None,
        };
        if !entries.drops_anything() && state_drop.is_none() {
            return Some(Vec::new());
        }
        Some(vec![
            entries.handed(),
            state_drop.unwrap_or(SwiftExpression::Literal(Literal::Nil)),
        ])
    }
}
