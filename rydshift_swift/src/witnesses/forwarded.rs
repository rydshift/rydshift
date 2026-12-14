//! The witness of `Iterator` of a box or a `&mut` of another iterator, which Rust's impls step
//! by the impl of what they reach: the runtime's `Box.Iterator` and `MutRef.Iterator`, and
//! `LentIterator` where the `&mut` is the object it borrows.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{LendingName, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

/// How the runtime writes Rust's impls of the iterator traits for a box or a `&mut`.
#[derive(Clone, Copy)]
enum Forwarding {
    /// As a member of what holds the iterator, `Box` or `MutRef`.
    Held,
    /// Over the object the `&mut` is.
    Lent,
}

fn forwarding(ty: &Type) -> Option<(Forwarding, &Type)> {
    if let Type::Std(StdType::Box, held) = ty {
        return Some((Forwarding::Held, held.first()?));
    }
    let Type::Reference {
        mutable: true,
        pointee,
    } = ty
    else {
        return None;
    };
    if !types::mutable_reference_is_object(pointee) {
        return Some((Forwarding::Held, pointee));
    }
    // An iterator of the runtime's is stepped as the class it is, behind a `&mut` too.
    types::iterators::yielded(pointee)
        .is_none()
        .then_some((Forwarding::Lent, pointee))
}

/// The proof of the impl of `proof`'s trait, an iterator trait, of what `proof`'s box or `&mut`
/// reaches, which Rust's impls of those traits for one hand their calls to.
pub(super) fn forwarded_impl(proof: &Proof) -> Option<&Proof> {
    let (_, reached) = forwarding(&proof.trait_ref.self_ty)?;
    proof.nested.iter().find(|nested| {
        nested.trait_ref.trait_id == proof.trait_ref.trait_id
            && nested.trait_ref.self_ty == *reached
    })
}

impl SwiftCodegen<'_> {
    /// The witness of `Iterator`, `DoubleEndedIterator` or `ExactSizeIterator` of a box or a
    /// `&mut`, `proof`, whose reached iterator's impl `inner` proves: the runtime's at that impl
    /// and the glue of the items.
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
                trait_ref: Box::new(TraitRef {
                    trait_id: TraitId::Std(StdTrait::Iterator),
                    self_ty: iterator.clone(),
                    arguments: Vec::new(),
                }),
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            });
        let arguments = vec![
            self.witness_type(inner, span)?,
            self.drop_glue_type(&item, span)?,
        ];
        let (member, lent) = if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator) {
            ("Iterator", LendingName::Iterator)
        } else if proof.trait_ref.trait_id == TraitId::Std(StdTrait::DoubleEndedIterator) {
            ("DoubleEndedIterator", LendingName::DoubleEndedIterator)
        } else {
            ("ExactSizeIterator", LendingName::ExactSizeIterator)
        };
        let (forwarding, _) = forwarding(&proof.trait_ref.self_ty)?;
        Some(match forwarding {
            Forwarding::Held => self
                .swift_type(&proof.trait_ref.self_ty, Some(span))?
                .member(member, arguments),
            Forwarding::Lent => runtime_type(Runtime::Lending(lent), arguments),
        })
    }

    /// What the iterator `ty` gives where it is known without a bound: a standard iterator's
    /// item, a non-generic impl's of the crate's, or that of what a box or a `&mut` reaches.
    fn reached_item(&self, ty: &Type) -> Option<Type> {
        match ty {
            Type::Std(StdType::Box, held) => self.reached_item(held.first()?),
            Type::Reference {
                mutable: true,
                pointee,
            } => self.reached_item(pointee),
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
