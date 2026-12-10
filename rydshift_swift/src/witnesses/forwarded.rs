//! The witness of `Iterator` of a box or a `&mut` of another iterator, which Rust's impls step
//! by the impl of what they reach: the runtime's `Box.Iterator` and `MutRef.Iterator`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;
use crate::types;

/// The proof that what `proof`'s box or `&mut` reaches is an iterator, where `proof` is of
/// `Iterator` of one, whose impl Rust's hands its steps to. A `&mut` of an object of the
/// runtime's is the object, whose impl is the object's own.
pub(super) fn forwarding_iterator(proof: &Proof) -> Option<&Proof> {
    if proof.trait_ref.trait_id != TraitId::Std(StdTrait::Iterator) {
        return None;
    }
    forwarded_impl(proof)
}

/// The proof of the impl of `proof`'s trait of what `proof`'s box or `&mut` reaches, which
/// Rust's impls of the iterator traits for one hand their calls to.
pub(super) fn forwarded_impl(proof: &Proof) -> Option<&Proof> {
    let reached = if let Type::Std(StdType::Box, held) = &proof.trait_ref.self_ty {
        held.first()?
    } else if let Type::Reference {
        mutable: true,
        pointee,
    } = &proof.trait_ref.self_ty
        && !types::mutable_reference_is_object(pointee)
    {
        &**pointee
    } else {
        return None;
    };
    proof.nested.iter().find(|nested| {
        nested.trait_ref.trait_id == proof.trait_ref.trait_id
            && nested.trait_ref.self_ty == *reached
    })
}

impl SwiftCodegen<'_> {
    /// The witness of `Iterator` of a box or a `&mut`, `proof`, whose reached iterator's impl
    /// `inner` proves: the runtime's `Box.Iterator` or `MutRef.Iterator`, at that impl and the
    /// glue of the items.
    pub(super) fn forwarding_iterator_witness(
        &self,
        proof: &Proof,
        inner: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let iterator = &inner.trait_ref.self_ty;
        let item = self
            .reached_item(iterator)
            .unwrap_or_else(|| Type::Projection {
                trait_ref: Box::new(inner.trait_ref.clone()),
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            });
        Some(
            self.swift_type(&proof.trait_ref.self_ty, Some(span))?
                .member(
                    "Iterator",
                    vec![
                        self.witness_type(inner, span)?,
                        self.drop_glue_type(&item, span)?,
                    ],
                ),
        )
    }

    /// The witness of `DoubleEndedIterator` or `ExactSizeIterator`, `name`, of a box or a
    /// `&mut`, `proof`, whose reached iterator's impl `inner` proves: the runtime's of the box
    /// or the borrow, at that impl and the glue of the items.
    pub(super) fn forwarding_extension_witness(
        &self,
        name: &str,
        proof: &Proof,
        inner: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let iterator = &inner.trait_ref.self_ty;
        let item = self
            .reached_item(iterator)
            .unwrap_or_else(|| Type::Projection {
                trait_ref: Box::new(TraitRef {
                    trait_id: TraitId::Std(StdTrait::Iterator),
                    self_ty: iterator.clone(),
                    arguments: Vec::new(),
                }),
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            });
        Some(
            self.swift_type(&proof.trait_ref.self_ty, Some(span))?
                .member(
                    name,
                    vec![
                        self.witness_type(inner, span)?,
                        self.drop_glue_type(&item, span)?,
                    ],
                ),
        )
    }

    /// What the iterator `ty` gives where it is known without a bound: a standard iterator's
    /// item, a non-generic impl's of the crate's, or that of what a box or a `&mut` reaches.
    fn reached_item(&self, ty: &Type) -> Option<Type> {
        match ty {
            Type::Std(StdType::Box, held) => self.reached_item(held.first()?),
            Type::Reference {
                mutable: true,
                pointee,
            } if !types::mutable_reference_is_object(pointee) => self.reached_item(pointee),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => {
                types::iterators::yielded(ty).or_else(|| self.context.index.iterator_item(ty))
            }
        }
    }
}
