//! What a bound by the standard library's `Iterator` or `Future` gives: generic code cannot know
//! what dropping one does, so whoever names the type it gives hands generic code a function that
//! drops one, as it does for a type parameter.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::generics::callable;
use crate::runtime::panic_type;
use crate::swift::{Expression, Param, Type as SwiftType};
use crate::types::{runtime_future_output, substituted, yielded};

/// The associated type a bound by `trait_id` gives values of, where it is one of the standard
/// library's whose values generic code drops.
fn given(trait_id: TraitId) -> Option<StdAssociatedType> {
    match trait_id {
        TraitId::Std(StdTrait::Iterator) => Some(StdAssociatedType::Item),
        TraitId::Std(StdTrait::Future) => Some(StdAssociatedType::Output),
        TraitId::Std(_) | TraitId::User(_) => None,
    }
}

/// The projection of what `bound` gives, by its trait.
fn projection(bound: &TraitRef, associated: StdAssociatedType) -> Type {
    Type::Projection {
        trait_ref: Box::new(bound.clone()),
        associated: AssociatedTypeId::Std(associated),
    }
}

/// The bounds among `bounds`, by their index, whose values of what they give generic code is
/// handed a function that drops: those of a type parameter whose projection no equality fixes,
/// which the resolver would have written as the type it is fixed to.
pub(crate) fn projected_bounds<'bound>(
    bounds: impl Iterator<Item = &'bound TraitRef>,
    projections: &[ProjectionEquality],
) -> Vec<(usize, &'bound TraitRef, StdAssociatedType)> {
    bounds
        .enumerate()
        .filter_map(|(index, bound)| {
            let associated = given(bound.trait_id)?;
            let fixed = projections
                .iter()
                .any(|equality| equality.projection == projection(bound, associated));
            (matches!(bound.self_ty, Type::Parameter(_)) && !fixed)
                .then_some((index, bound, associated))
        })
        .collect()
}

/// The name of the function that drops what the bound of index `index` gives.
fn projected_drop_name(index: usize, associated: StdAssociatedType) -> String {
    format!("drop{}{index}", associated.as_str())
}

impl SwiftCodegen<'_> {
    /// The drop functions of what `bounds` give, by the projection each drops, as an item binds
    /// them for its body.
    pub(crate) fn projected_drops<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        projections: &[ProjectionEquality],
    ) -> Vec<(Type, String)> {
        projected_bounds(bounds, projections)
            .into_iter()
            .map(|(index, bound, associated)| {
                (
                    projection(bound, associated),
                    projected_drop_name(index, associated),
                )
            })
            .collect()
    }

    /// The parameters of the drop functions the item being generated is handed for what its
    /// bounds give.
    pub(crate) fn projected_drop_params(&self, span: SpanId) -> Option<Vec<Param>> {
        self.projected
            .borrow()
            .iter()
            .map(|(projected, name)| {
                Some(Param {
                    label: None,
                    name: name.clone(),
                    ty: SwiftType::Function {
                        params: vec![self.swift_type(projected, Some(span))?],
                        throws: Some(Box::new(panic_type())),
                        output: Box::new(SwiftType::unit()),
                    },
                    inout: false,
                })
            })
            .collect()
    }

    /// What `projected`, a projection of what a bound by the standard library gives, is where the
    /// type the bound is of is known: the resolver leaves one of the runtime's future or iterator,
    /// or of a type with an impl of the crate's, written as the projection.
    pub(crate) fn known_projection(&self, projected: &Type) -> Option<Type> {
        let Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(associated),
        } = projected
        else {
            return None;
        };
        if given(trait_ref.trait_id) != Some(*associated) {
            return None;
        }
        let known = match associated {
            StdAssociatedType::Output => runtime_future_output(&trait_ref.self_ty).cloned(),
            StdAssociatedType::Item => yielded(&trait_ref.self_ty),
            StdAssociatedType::Target
            | StdAssociatedType::IntoIter
            | StdAssociatedType::Err
            | StdAssociatedType::Error
            | StdAssociatedType::Hasher
            | StdAssociatedType::Owned => None,
        };
        known.or_else(|| {
            self.context
                .index
                .impl_of(trait_ref.trait_id, &trait_ref.self_ty)?
                .associated_types
                .iter()
                .find(|value| value.id == AssociatedTypeId::Std(*associated))
                .map(|value| value.ty.clone())
        })
    }

    /// The function this code is handed that drops a value of `projected`, where it is handed one.
    pub(crate) fn projected_drop(&self, projected: &Type) -> Option<String> {
        self.projected
            .borrow()
            .iter()
            .find(|(held, _)| held == projected)
            .map(|(_, name)| name.clone())
    }

    /// The drop functions a call of an item with `bounds` and `projections` hands it, one for what
    /// each bound it is handed one for gives, by the call's `proofs`: the drop of the type the
    /// proof's impl gives, or the function this code was handed for its own bound.
    pub(crate) fn projected_drop_functions<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
        projections: &[ProjectionEquality],
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        // The proofs are of the witnessed bounds, in order.
        let witnessed: Vec<usize> = bounds
            .clone()
            .enumerate()
            .filter(|(_, bound)| self.witnessed(bound.trait_id))
            .map(|(index, _)| index)
            .collect();
        let proofs: Vec<&Proof> = proofs
            .iter()
            .filter(|proof| !callable(proof.trait_ref.trait_id))
            .collect();
        let mut functions = Vec::new();
        for (index, _, associated) in projected_bounds(bounds, projections) {
            let Some(proof) = witnessed
                .iter()
                .position(|witness| *witness == index)
                .and_then(|position| proofs.get(position))
            else {
                self.error(
                    span,
                    "rydshift: a call with other than a proof of each of its bounds",
                );
                return None;
            };
            functions.push(self.given_drop(proof, associated, span)?);
        }
        Some(functions)
    }

    /// What drops a value of what the impl `proof` selects gives.
    fn given_drop(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<Expression> {
        let given = match &proof.source {
            // This code's own bound: the function it was handed for it.
            ProofSource::EnclosingBound { index, supertraits } if supertraits.is_empty() => {
                let bound = self
                    .bounds
                    .borrow()
                    .iter()
                    .find(|(position, _)| position == index)
                    .map(|(_, bound)| bound.clone());
                if let Some(name) =
                    bound.and_then(|bound| self.projected_drop(&projection(&bound, associated)))
                {
                    return Some(Expression::name(&name));
                }
                return self.unsupported(
                    Some(span),
                    "generic code handed what a bound of the standard library's gives, where nothing drops it",
                );
            }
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
                substituted(
                    &value.ty,
                    &implementation.generics.params,
                    &proof.type_arguments,
                )
            }
            ProofSource::Standard | ProofSource::Builtin => {
                let known = match associated {
                    StdAssociatedType::Output => {
                        runtime_future_output(&proof.trait_ref.self_ty).cloned()
                    }
                    StdAssociatedType::Item => yielded(&proof.trait_ref.self_ty),
                    StdAssociatedType::Target
                    | StdAssociatedType::IntoIter
                    | StdAssociatedType::Err
                    | StdAssociatedType::Error
                    | StdAssociatedType::Hasher
                    | StdAssociatedType::Owned => None,
                };
                let Some(known) = known else {
                    return self.unsupported(
                        Some(span),
                        "generic code handed what this impl of the standard library's gives",
                    );
                };
                known
            }
            ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_) => {
                return self.unsupported(
                    Some(span),
                    "generic code handed what this impl of the standard library's gives",
                );
            }
        };
        self.dropping_closure(&given, span)
    }
}
