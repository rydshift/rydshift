//! The witnesses of the standard library's impls of `SliceIndex`: a position or a range of them
//! over a slice, a range over text, and a pair of `Bound`s over either; the runtime's of an
//! object of it; and the `Index` of a slice, a vector or text by an index generic code is handed,
//! which reaches what its `SliceIndex` does.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, IntType, StdAssociatedType, TraitObject, Type};

use super::conversions::Lending;
use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::mutable_reference_is_object;

/// Whether `index` is a range of positions, which the runtime's `PositionRange` is.
fn position_range(index: &Type) -> bool {
    match index {
        Type::Std(
            StdType::Range
            | StdType::RangeInclusive
            | StdType::RangeFrom
            | StdType::RangeTo
            | StdType::RangeToInclusive,
            parts,
        ) => parts.first() == Some(&Type::Int(IntType::Usize)),
        Type::Std(StdType::RangeFull, _) => true,
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Host(_) => false,
    }
}

/// Whether `index` is a pair of `Bound`s of positions.
fn bound_pair(index: &Type) -> bool {
    matches!(index, Type::Tuple(parts)
    if parts.len() == 2 && parts.iter().all(|part| {
        matches!(part, Type::Std(StdType::Bound, held) if held.first() == Some(&Type::Int(IntType::Usize)))
    }))
}

impl SwiftCodegen<'_> {
    /// The witness of the standard impl of `SliceIndex` `proof` selects.
    pub(super) fn slice_index_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let index = &proof.trait_ref.self_ty;
        let container = self.library_argument(proof, span)?;
        let unsupported = || {
            self.error(
                span,
                "rydshift: a `SliceIndex` of what is no slice or text, or by no index of one",
            );
            None
        };
        match container {
            Type::Slice(element) => {
                let slices =
                    runtime_type(Runtime::Slices, vec![self.swift_type(element, Some(span))?]);
                if *index == Type::Int(IntType::Usize) {
                    let name = if mutable_reference_is_object(element) {
                        "ByPositionObject"
                    } else {
                        "ByPosition"
                    };
                    Some(slices.member(name, Vec::new()))
                } else if position_range(index) {
                    Some(slices.member("ByRange", vec![self.swift_type(index, Some(span))?]))
                } else if bound_pair(index) {
                    Some(slices.member("ByBounds", Vec::new()))
                } else {
                    unsupported()
                }
            }
            Type::Str if position_range(index) => Some(
                runtime_type(Runtime::Str, Vec::new())
                    .member("ByRange", vec![self.swift_type(index, Some(span))?]),
            ),
            Type::Str if bound_pair(index) => {
                Some(runtime_type(Runtime::Str, Vec::new()).member("ByBounds", Vec::new()))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => unsupported(),
        }
    }

    /// The runtime's impl of `SliceIndex` of an object of it, `object`, which Rust never calls, as
    /// each method takes the index by value and an unsized object is none: generic at what it
    /// indexes and what it reaches, each borrowed and lent, as generic code bound by it names them.
    pub(crate) fn object_slice_index_witness(
        &self,
        object: &TraitObject,
        span: SpanId,
    ) -> Option<SwiftType> {
        let output = object
            .associated
            .iter()
            .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Output));
        let (Some(container), Some((_, output))) = (object.arguments.first(), output) else {
            self.error(
                span,
                "rydshift: a trait object without the type it binds its trait's associated type to",
            );
            return None;
        };
        Some(Runtime::DynAuto.ty(Vec::new()).member(
            "SliceIndex",
            vec![
                self.swift_type(container, Some(span))?,
                self.swift_type(&Lending::Mutable.of(container), Some(span))?,
                self.swift_type(output, Some(span))?,
                self.swift_type(&Lending::Mutable.of(output), Some(span))?,
            ],
        ))
    }

    /// The witness of `Index` or `IndexMut` of a slice, a vector or text by an index generic code
    /// is handed, where `proof` selects such an impl: what the `SliceIndex` it is bound by reaches.
    pub(super) fn generic_index_witness(
        &self,
        proof: &Proof,
        mutable: bool,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let index = proof.trait_ref.arguments.first()?;
        if !matches!(index, Type::Parameter(_) | Type::Projection { .. }) {
            return None;
        }
        let Some(indexing) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::SliceIndex))
        else {
            self.error(
                span,
                "rydshift: an index generic code is handed, without its `SliceIndex`",
            );
            return Some(None);
        };
        let Some(indexing) = self.witness_type(indexing, span) else {
            return Some(None);
        };
        let name = if mutable { "IndexMutBy" } else { "IndexBy" };
        let held = proof.trait_ref.self_ty.peel_references();
        let element = |element: &Type| self.swift_type(element, Some(span));
        let (runtime, arguments) = match held {
            Type::Slice(held) => (Runtime::Slices, vec![element(held)?]),
            Type::Std(StdType::Vec, parts) if let Some(held) = parts.first() => {
                (Runtime::Vec, vec![element(held)?])
            }
            Type::Str => (Runtime::Str, Vec::new()),
            Type::Std(StdType::String, _) => (Runtime::RustString, Vec::new()),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => {
                self.error(
                    span,
                    "rydshift: an index generic code is handed, of what is no slice or text",
                );
                return Some(None);
            }
        };
        Some(Some(
            runtime_type(runtime, arguments).member(name, vec![indexing]),
        ))
    }
}
