//! What a proof gives for an associated type of its trait, which projected drop analysis drops
//! by: an impl of the crate's names it, a standard impl gives what the runtime knows, and a bound
//! gives the projection itself.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::GenericArgument;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::{made_iterator, projection};
use crate::SwiftCodegen;
use crate::types::iterators::yielded;
use crate::types::runtime_future_output;
use crate::types::substituted::substituted;

impl SwiftCodegen<'_> {
    /// The type of what the impl `proof` selects gives as `associated`: the type its impl of the
    /// crate's names, or what the standard library's gives.
    pub(crate) fn given_type(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<Type> {
        if associated == StdAssociatedType::Content {
            return Some(projection(&proof.trait_ref, associated));
        }
        match &proof.source {
            ProofSource::Local(implementation) => {
                let Some(implementation) = self.context.index.implementation(*implementation)
                else {
                    self.error(span, "rydshift: a trait impl the crate does not have");
                    return None;
                };
                let Some(value) = implementation
                    .associated_types
                    .iter()
                    .find(|value| value.id == AssociatedTypeId::Std(associated))
                else {
                    self.error(
                        span,
                        "rydshift: a trait impl without an associated type its trait declares",
                    );
                    return None;
                };
                Some(substituted(
                    &value.ty,
                    &implementation.generics.params,
                    &proof.type_arguments,
                ))
            }
            // What an impl of `IntoIterator` makes is the iterator its proof is handed, which
            // gives its items.
            ProofSource::Standard | ProofSource::Builtin
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator) =>
            {
                let Some(made) = made_iterator(proof) else {
                    self.error(
                        span,
                        "rydshift: an `IntoIterator` proof without the proof of what it makes",
                    );
                    return None;
                };
                match associated {
                    StdAssociatedType::IntoIter => Some(made.trait_ref.self_ty.clone()),
                    StdAssociatedType::Item => self.given_type(made, StdAssociatedType::Item, span),
                    StdAssociatedType::Output
                    | StdAssociatedType::Content
                    | StdAssociatedType::Target
                    | StdAssociatedType::Err
                    | StdAssociatedType::Error
                    | StdAssociatedType::Hasher
                    | StdAssociatedType::Residual
                    | StdAssociatedType::TryType
                    | StdAssociatedType::Owned => {
                        self.error(
                            span,
                            "rydshift: IntoIterator drop analysis requested an unrelated associated type",
                        );
                        None
                    }
                }
            }
            // `&mut I` and `Box<I>` are iterators by `I`'s impl, which gives their items.
            ProofSource::Standard | ProofSource::Builtin
                if associated == StdAssociatedType::Item
                    && let Some(inner) = forwarded_iterator(&proof.trait_ref.self_ty)
                    && let Some(held) = proof.nested.iter().find(|nested| {
                        nested.trait_ref.self_ty == *inner
                            && matches!(
                                nested.trait_ref.trait_id,
                                TraitId::Std(
                                    StdTrait::Iterator
                                        | StdTrait::DoubleEndedIterator
                                        | StdTrait::ExactSizeIterator
                                )
                            )
                    }) =>
            {
                self.given_type(held, StdAssociatedType::Item, span)
            }
            // A pointer to a future gives what the future does.
            ProofSource::Standard | ProofSource::Builtin
                if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Future)
                    && runtime_future_output(&proof.trait_ref.self_ty).is_none()
                    && let Some(held) = proof.nested.iter().find(|nested| {
                        nested.trait_ref.trait_id == TraitId::Std(StdTrait::Future)
                    }) =>
            {
                self.given_type(held, associated, span)
            }
            ProofSource::Standard | ProofSource::Builtin => {
                let known =
                    self.standard_given_type(proof, associated)
                        .or_else(|| match associated {
                            StdAssociatedType::Output => {
                                runtime_future_output(&proof.trait_ref.self_ty).cloned()
                            }
                            StdAssociatedType::Item => yielded(&proof.trait_ref.self_ty),
                            StdAssociatedType::Hasher
                                if proof.trait_ref.trait_id
                                    == TraitId::Std(StdTrait::BuildHasher) =>
                            {
                                self.known_projection(&projection(&proof.trait_ref, associated))
                            }
                            StdAssociatedType::Content
                            | StdAssociatedType::Target
                            | StdAssociatedType::IntoIter
                            | StdAssociatedType::Err
                            | StdAssociatedType::Error
                            | StdAssociatedType::Hasher
                            | StdAssociatedType::Residual
                            | StdAssociatedType::TryType
                            | StdAssociatedType::Owned => None,
                        });
                let Some(known) = known else {
                    self.error(
                        span,
                        "rydshift: a standard projected drop proof does not reveal its associated type",
                    );
                    return None;
                };
                Some(known)
            }
            // A bound this code is handed: what it gives, which the function it was handed drops.
            ProofSource::EnclosingBound { .. } => Some(projection(&proof.trait_ref, associated)),
            // A trait object's impl gives what the object's type fixes, as `Output` of a
            // `dyn Future<Output = T>` and `Item` of a `dyn Iterator<Item = T>`.
            ProofSource::Vtable { .. }
                if let Type::TraitObject(object) = &proof.trait_ref.self_ty
                    && let Some((_, fixed)) = object
                        .associated
                        .iter()
                        .find(|(id, _)| *id == AssociatedTypeId::Std(associated)) =>
            {
                Some(fixed.clone())
            }
            ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => {
                self.error(
                    span,
                    "rydshift: projected drop analysis received a proof source without an associated type",
                );
                None
            }
        }
    }

    /// The type the impl of the crate's `proof` selects gives as its associated type
    /// `associated`, of the types the proof instantiates it at.
    pub(crate) fn given_associated(
        &self,
        proof: &Proof,
        associated: &AssociatedTypeId,
        span: SpanId,
    ) -> Option<Type> {
        // What conforms for a value is the impl's own, where the type is named.
        if *associated == AssociatedTypeId::Std(StdAssociatedType::Content) {
            return Some(projection(&proof.trait_ref, StdAssociatedType::Content));
        }
        let ProofSource::Local(symbol) = proof.source else {
            self.error(
                span,
                "rydshift: the associated type of an impl of the crate's asked of another proof",
            );
            return None;
        };
        let Some(implementation) = self.context.index.implementation(symbol) else {
            self.error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let Some(value) = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)
        else {
            self.error(
                span,
                "rydshift: a trait impl without an associated type its trait declares",
            );
            return None;
        };
        Some(substituted(
            &value.ty,
            &implementation.generics.params,
            &proof.type_arguments,
        ))
    }

    /// What `projection` is where `proof`, an impl of the crate's, proves its bound: the value the
    /// impl gives its type, a type generic over parameters of its own at the arguments the
    /// projection gives them, after its trait's.
    pub(crate) fn given_projection(
        &self,
        proof: &Proof,
        projection: &Type,
        span: SpanId,
    ) -> Option<Type> {
        let Type::Projection {
            trait_ref,
            associated,
        } = projection
        else {
            self.error(
                span,
                "rydshift: the value of what is no projection asked of an impl",
            );
            return None;
        };
        let ProofSource::Local(symbol) = proof.source else {
            return self.given_associated(proof, associated, span);
        };
        let implementation = self.context.index.implementation(symbol);
        let value = implementation.and_then(|implementation| {
            implementation
                .associated_types
                .iter()
                .find(|value| value.id == *associated)
        });
        let given = self.given_associated(proof, associated, span)?;
        let (Some(implementation), Some(value)) = (implementation, value) else {
            return Some(given);
        };
        let trait_arguments = implementation
            .trait_ref
            .as_ref()
            .map_or(0, |implemented| implemented.arguments.len());
        let own: Vec<GenericArgument> = trait_ref
            .arguments
            .iter()
            .skip(trait_arguments)
            .cloned()
            .collect();
        Some(given.with_arguments(&|parameter| {
            value
                .own_params
                .iter()
                .position(|param| param.id == *parameter)
                .and_then(|position| {
                    let argument: Option<&GenericArgument> = own.get(position);
                    argument.cloned()
                })
        }))
    }
}

/// What `ty` forwards the iterator traits to, where it is a `&mut` or a box of an iterator.
fn forwarded_iterator(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Reference {
            mutable: true,
            pointee,
        } => Some(pointee),
        Type::Std(StdType::Box, parts) => parts.first(),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => None,
    }
}
