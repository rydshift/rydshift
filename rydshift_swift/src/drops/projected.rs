//! What a bound by the standard library's `Iterator`, `Future` or `IntoIterator` gives: generic
//! code cannot know what dropping one does, so whoever names the type it gives hands generic code
//! a function that drops one, as it does for a type parameter. The error of a bound by `FromStr`,
//! `TryFrom` or `TryInto` is dropped by the bound's witness, whose protocol has its drop.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::generics::callables::callable;
use crate::runtime::panic_type;
use crate::swift::{Declaration, Expression, Function as SwiftFunction, Param, Type as SwiftType};
use crate::types::{runtime_future_output, substituted, yielded};
use crate::witnesses::associated::associated_drop;

/// The associated types a bound by `trait_id` gives values of, where it is one of the standard
/// library's whose values generic code drops: what `into_iter` makes, then what that gives.
fn given(trait_id: TraitId) -> &'static [StdAssociatedType] {
    match trait_id {
        TraitId::Std(StdTrait::Iterator) => &[StdAssociatedType::Item],
        TraitId::Std(StdTrait::Future) => &[StdAssociatedType::Output],
        TraitId::Std(StdTrait::IntoIterator) => {
            &[StdAssociatedType::IntoIter, StdAssociatedType::Item]
        }
        TraitId::Std(_) | TraitId::User(_) => &[],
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
        .filter(|(_, bound)| matches!(bound.self_ty, Type::Parameter(_)))
        .flat_map(move |(index, bound)| {
            given(bound.trait_id)
                .iter()
                .filter(move |associated| {
                    !projections
                        .iter()
                        .any(|equality| equality.projection == projection(bound, **associated))
                })
                .map(move |associated| (index, bound, *associated))
        })
        .collect()
}

/// The name of the function that drops what the bound of index `index` gives.
fn projected_drop_name(index: usize, associated: StdAssociatedType) -> String {
    format!("drop{}{index}", associated.as_str())
}

/// The proof among what an impl of `IntoIterator` is handed that what its `into_iter` makes is
/// an iterator.
fn made_iterator(proof: &Proof) -> Option<&Proof> {
    proof
        .nested
        .iter()
        .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator))
}

/// Whether the runtime's protocol of `trait_id` drops what an impl gives as `associated`.
fn dropped_by_witness(trait_id: TraitId, associated: StdAssociatedType) -> bool {
    matches!(
        (trait_id, associated),
        (TraitId::Std(StdTrait::FromStr), StdAssociatedType::Err)
            | (
                TraitId::Std(StdTrait::TryFrom | StdTrait::TryInto),
                StdAssociatedType::Error
            )
    )
}

impl SwiftCodegen<'_> {
    /// Whether what `trait_ref`, a bound of the item being generated, gives as `associated` is
    /// dropped by the bound's witness.
    pub(crate) fn witness_drops(
        &self,
        trait_ref: &TraitRef,
        associated: StdAssociatedType,
    ) -> bool {
        dropped_by_witness(trait_ref.trait_id, associated)
            && self
                .bounds
                .borrow()
                .iter()
                .any(|(_, bound)| bound == trait_ref)
    }

    /// The member of the witness of `implementation` that drops `ty`, what it gives as
    /// `associated`, where its trait's protocol has one. The witness is handed nothing that drops a
    /// value of the impl's type parameters.
    pub(crate) fn given_drop_member(
        &self,
        implementation: &Impl,
        associated: StdAssociatedType,
        ty: &Type,
        place: SpanId,
    ) -> Option<Declaration> {
        let mut named = Vec::new();
        ty.collect_parameters(&mut named);
        if implementation
            .generics
            .params
            .iter()
            .any(|param| param.may_need_drop && named.contains(&param.id))
        {
            return self.unsupported(
                Some(place),
                "the drop of what an impl of the crate's gives that is of its type parameters",
            );
        }
        Some(Declaration::Function(SwiftFunction {
            name: associated_drop(associated.as_str()),
            is_static: true,
            generics: Vec::new(),
            params: vec![Param {
                label: None,
                name: "value".to_owned(),
                ty: self.swift_type(ty, Some(place))?,
                inout: false,
            }],
            throws: Some(panic_type()),
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(self.drop_value(ty, Expression::name("value"), place)?),
        }))
    }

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
        if !given(trait_ref.trait_id).contains(associated) {
            return None;
        }
        // An iterator of the runtime's is what its `into_iter` makes, and gives what it does.
        let known = match associated {
            StdAssociatedType::Output => runtime_future_output(&trait_ref.self_ty).cloned(),
            StdAssociatedType::Item => yielded(&trait_ref.self_ty),
            StdAssociatedType::IntoIter => yielded(&trait_ref.self_ty)
                .is_some()
                .then(|| trait_ref.self_ty.clone()),
            StdAssociatedType::Target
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
            .filter(|(_, bound)| self.witnessed(bound))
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

    /// The bound at `index` of the item being generated.
    fn enclosing_bound(&self, index: usize) -> Option<TraitRef> {
        self.bounds
            .borrow()
            .iter()
            .find(|(position, _)| *position == index)
            .map(|(_, bound)| bound.clone())
    }

    /// What drops a value of what the impl `proof` selects gives.
    fn given_drop(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<Expression> {
        // This code's own bound: the function it was handed for it.
        if let ProofSource::EnclosingBound { index, supertraits } = &proof.source
            && supertraits.is_empty()
        {
            if let Some(name) = self
                .enclosing_bound(*index)
                .and_then(|bound| self.projected_drop(&projection(&bound, associated)))
            {
                return Some(Expression::name(&name));
            }
            return self.unsupported(
                Some(span),
                "generic code handed what a bound of the standard library's gives, where nothing drops it",
            );
        }
        let given = self.given_type(proof, associated, span)?;
        self.dropping_closure(&given, span)
    }

    /// The type of what the impl `proof` selects gives as `associated`: the type its impl of the
    /// crate's names, or what the standard library's gives.
    pub(crate) fn given_type(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<Type> {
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
                    | StdAssociatedType::Target
                    | StdAssociatedType::Err
                    | StdAssociatedType::Error
                    | StdAssociatedType::Hasher
                    | StdAssociatedType::Owned => self.unsupported(
                        Some(span),
                        "generic code handed what this impl of the standard library's gives",
                    ),
                }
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
                Some(known)
            }
            // A bound this code is handed: what it gives, which the function it was handed drops.
            ProofSource::EnclosingBound { index, supertraits } if supertraits.is_empty() => {
                let Some(bound) = self.enclosing_bound(*index) else {
                    self.error(
                        span,
                        "rydshift: a proof by a bound the item does not declare",
                    );
                    return None;
                };
                Some(projection(&bound, associated))
            }
            ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_) => self.unsupported(
                Some(span),
                "generic code handed what this impl of the standard library's gives",
            ),
        }
    }
}
