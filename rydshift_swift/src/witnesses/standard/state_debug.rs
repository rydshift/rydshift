//! The `Debug` witnesses of the standard iterators Swift holds as the runtime's `Iter` superclass,
//! which write state of their own: the adapters that keep more than what they adapt, the
//! collections' iterators, the runs and windows of a slice, and a `char`'s escape. Each is the
//! runtime's witness of its class, read through `IterDebug`, which finds the class it is.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

mod stateful;

/// The runtime's class `name`, of `arguments`.
pub(super) fn runtime_named(name: &str, arguments: Vec<SwiftType>) -> SwiftType {
    SwiftType::Named {
        path: vec![MODULE.to_owned(), name.to_owned()],
        arguments,
    }
}

impl SwiftCodegen<'_> {
    /// The proofs of `Debug` among `proof`'s nested ones, in order: the impl bounds traits of
    /// other kinds among them.
    fn debug_parts<'proof>(&self, proof: &'proof Proof) -> Vec<&'proof Proof> {
        proof
            .nested
            .iter()
            .filter(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
            })
            .collect()
    }

    /// The witness of the `Debug` of an item `yielded`, or of a part of one, by the part `index` of
    /// `proof`: of the place of what the part writes where the iterator gives a shared reference to
    /// one whose place the crate keeps.
    fn yielded_debug(
        &self,
        yielded: Option<&Type>,
        proof: &Proof,
        index: usize,
        span: SpanId,
    ) -> Option<SwiftType> {
        let inner = self.debug_part(proof, index, span)?;
        let written = self
            .debug_parts(proof)
            .get(index)
            .map(|part| &part.trait_ref.self_ty);
        let Some(item @ Type::Reference { pointee, .. }) = yielded else {
            return Some(inner);
        };
        if written != Some(pointee.as_ref()) || !self.held_reference(item) {
            return Some(inner);
        }
        Some(
            self.swift_type(item, Some(span))?
                .member("Debug", vec![inner]),
        )
    }

    /// The witness of the `Debug` part `index` of `proof`.
    fn debug_part(&self, proof: &Proof, index: usize, span: SpanId) -> Option<SwiftType> {
        let Some(part) = self.debug_parts(proof).get(index).copied() else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without the `Debug` its impl is bound by",
            );
            return None;
        };
        self.witness_type(part, span)
    }

    /// The `Debug` part `index` of `proof`, of an iterator Swift holds as the runtime's `Iter`:
    /// read through `IterDebug` of what it yields.
    fn iterator_part(&self, proof: &Proof, index: usize, span: SpanId) -> Option<SwiftType> {
        let Some(part) = self.debug_parts(proof).get(index).copied() else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without the `Debug` its impl is bound by",
            );
            return None;
        };
        let Some(item) = types::iterators::yielded(&part.trait_ref.self_ty) else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without its nested item type",
            );
            return None;
        };
        Some(runtime_type(
            Runtime::IterDebug,
            vec![
                self.swift_type(&item, Some(span))?,
                self.witness_type(part, span)?,
            ],
        ))
    }

    /// The `Debug` of `lent`, a `&mut` of what the `Debug` part `index` of `proof` writes: that
    /// part's where Swift holds the borrow as the object, and a `MutRef`'s of it otherwise.
    fn lent_debug(
        &self,
        lent: Option<&Type>,
        proof: &Proof,
        index: usize,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(Type::Reference {
            mutable: true,
            pointee,
        }) = lent
        else {
            self.error(
                span,
                "rydshift: a mutable iterator's `Debug` of an item it lends no `&mut` of",
            );
            return None;
        };
        let inner = self.debug_part(proof, index, span)?;
        if types::mutable_reference_is_object(pointee) {
            return Some(inner);
        }
        Some(
            runtime_type(Runtime::MutRef, vec![self.swift_type(pointee, Some(span))?])
                .member("Debug", vec![inner]),
        )
    }

    /// What `ty`, an iterator, yields, in Swift.
    fn yielded_type(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let Some(item) = types::iterators::yielded(ty) else {
            self.error(
                span,
                "rydshift: an iterator's `Debug` without its item type",
            );
            return None;
        };
        self.swift_type(&item, Some(span))
    }

    /// A map's pairs, as a list of tuples of its keys' and its values' `Debug`.
    pub(super) fn entries_debug(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let item = types::iterators::yielded(&proof.trait_ref.self_ty);
        let part = |index: usize| match &item {
            Some(Type::Tuple(parts)) => parts.get(index),
            Some(_) | None => None,
        };
        Some(runtime_named(
            "EntriesDebug",
            vec![
                self.yielded_debug(part(0), proof, 0, span)?,
                self.yielded_debug(part(1), proof, 1, span)?,
            ],
        ))
    }

    /// A map's keys or values, as a list.
    pub(super) fn listed_debug(&self, ty: &Type, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        Some(runtime_named(
            "ListedDebug",
            vec![
                self.yielded_type(ty, span)?,
                self.yielded_debug(types::iterators::yielded(ty).as_ref(), proof, 0, span)?,
            ],
        ))
    }

    /// A map's `IntoKeys` or `IntoValues`: what its entries still hold of the half it gives.
    pub(super) fn half_debug(
        &self,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let (Some(key), Some(value)) = (arguments.first(), arguments.get(1)) else {
            self.error(
                span,
                "rydshift: a map's half without its key and value types",
            );
            return None;
        };
        let item = self.yielded_type(ty, span)?;
        let half = runtime_named(
            "MapHalf",
            vec![
                self.swift_type(key, Some(span))?,
                self.swift_type(value, Some(span))?,
                item.clone(),
            ],
        )
        .member("Debug", vec![self.debug_part(proof, 0, span)?]);
        Some(runtime_type(Runtime::IterDebug, vec![item, half]))
    }

    /// A search of text the runtime's class `name` is, which writes itself: a split, its whitespace
    /// filter, or the lines of text.
    pub(super) fn text_search_debug(
        &self,
        name: &str,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        Some(runtime_type(
            Runtime::IterDebug,
            vec![
                self.yielded_type(ty, span)?,
                runtime_named(name, Vec::new()).member("Debug", Vec::new()),
            ],
        ))
    }

    /// A slice's chunks or windows, the runtime's class `name`: what is left of the slice.
    pub(super) fn windows_debug(
        &self,
        name: &str,
        ty: &Type,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(element) = arguments.first() else {
            self.error(span, "rydshift: a slice's windows without its element type");
            return None;
        };
        let windows = runtime_named(name, vec![self.swift_type(element, Some(span))?])
            .member("Debug", vec![self.debug_part(proof, 0, span)?]);
        Some(runtime_type(
            Runtime::IterDebug,
            vec![self.yielded_type(ty, span)?, windows],
        ))
    }
}
