//! What a bound by the standard library's `Iterator`, `Future` or `IntoIterator` gives: generic
//! code cannot know what dropping one does, so whoever names the type it gives hands generic code
//! its glue type, as it does for a type parameter. The error of a bound by `FromStr`,
//! `TryFrom` or `TryInto`, what an operator gives and what `IntoIterator` makes, is dropped by the
//! bound's witness, whose protocol has its drop.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::generics::Witnesses;
use crate::generics::callables::callable;
use crate::runtime::{Runtime, panics};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Relation, Requirement,
    Type as SwiftType,
};
use crate::types::{runtime_future_output, substituted, yielded};
use crate::witnesses::associated::associated_drop;

mod associated;
mod defaults;
mod known;
mod standard;
mod supertraits;
mod witnesses;

/// What a bound of the code being generated gives, and how that code reaches its glue.
#[derive(Clone)]
pub(crate) struct Projected {
    pub(crate) projection: Type,
    pub(crate) glue: ProjectedGlue,
}

/// How code reaches the glue of what a bound of its gives.
#[derive(Clone)]
pub(crate) enum ProjectedGlue {
    /// A function is handed it: the metatype parameter `param` of its glue type `glue`, which the
    /// function declares.
    Handed { param: String, glue: String },
    /// The witness the code is a member of, or the protocol its default is of, has it.
    Held(SwiftType),
}

/// The associated types a bound by `trait_id` gives values of, where it is one of the standard
/// library's whose values generic code drops: what `into_iter` makes, then what that gives.
pub(super) fn given(trait_id: TraitId) -> &'static [StdAssociatedType] {
    match trait_id {
        TraitId::Std(StdTrait::Iterator) => &[StdAssociatedType::Item],
        TraitId::Std(StdTrait::Future) => &[StdAssociatedType::Output],
        TraitId::Std(StdTrait::IntoIterator) => {
            &[StdAssociatedType::IntoIter, StdAssociatedType::Item]
        }
        TraitId::Std(StdTrait::Deref) => &[StdAssociatedType::Target],
        TraitId::Std(StdTrait::ToOwned) => &[StdAssociatedType::Owned],
        TraitId::Std(StdTrait::Index) => &[StdAssociatedType::Output],
        TraitId::Std(StdTrait::BuildHasher) => &[StdAssociatedType::Hasher],
        TraitId::Std(_) | TraitId::User(_) => &[],
    }
}

/// The projection of what `bound` gives, by its trait.
pub(super) fn projection(bound: &TraitRef, associated: StdAssociatedType) -> Type {
    Type::Projection {
        trait_ref: Box::new(bound.clone()),
        associated: AssociatedTypeId::Std(associated),
    }
}

/// The bounds among `bounds`, by their index, whose values of what they give generic code is
/// handed a glue type for: those of a type parameter whose projection no equality fixes,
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

/// The name of the metatype parameter that drops what the bound of index `index` gives.
fn projected_drop_parameter(index: usize, associated: StdAssociatedType) -> String {
    format!("drop{}{index}", associated.as_str())
}

/// The name of the glue type that drops what the bound of `index` gives.
pub(super) fn projected_glue_name(index: usize, associated: StdAssociatedType) -> String {
    format!("Drop{}{index}", associated.as_str())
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
            | (
                TraitId::Std(StdTrait::Binary(_) | StdTrait::Unary(_)),
                StdAssociatedType::Output
            )
            | (
                TraitId::Std(StdTrait::IntoIterator),
                StdAssociatedType::IntoIter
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

    /// The member of the witness of an impl that drops `ty`, what it gives as `associated`, where
    /// its trait's protocol has one: a value of the impl's type parameters in it is dropped by the
    /// glue the witness is handed.
    pub(crate) fn given_drop_member(
        &self,
        associated: StdAssociatedType,
        ty: &Type,
        place: SpanId,
    ) -> Option<Declaration> {
        Some(Declaration::Function(SwiftFunction {
            name: associated_drop(associated.as_str()),
            is_static: true,
            generics: Vec::new(),
            params: vec![Param {
                escaping: true,
                label: None,
                name: "value".to_owned(),
                ty: self.swift_type(ty, Some(place))?,
                inout: false,
            }],
            throws: Some(panics()),
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(self.drop_value(ty, Expression::name("value"), place)?),
        }))
    }

    /// The glue types of what `bounds` give, by the projection each drops, as an item binds
    /// them for its body.
    pub(crate) fn projected_drops<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        projections: &[ProjectionEquality],
    ) -> Vec<Projected> {
        self.expanded_projected_bounds(bounds, projections)
            .into_iter()
            .map(|projected| Projected {
                projection: projection(&projected.trait_ref, projected.associated),
                glue: ProjectedGlue::Handed {
                    param: projected_drop_parameter(projected.index, projected.associated),
                    glue: projected_glue_name(projected.index, projected.associated),
                },
            })
            .collect()
    }

    /// Declares the glue type of each projection the current item is handed.
    pub(crate) fn projected_drop_generics(
        &self,
        witnesses: &mut Witnesses,
        span: SpanId,
    ) -> Option<()> {
        for projected in self.projected.borrow().iter() {
            let ProjectedGlue::Handed { glue, .. } = &projected.glue else {
                continue;
            };
            witnesses.generics.push(Generic {
                name: glue.clone(),
                conforms: Some(Runtime::DropGlue.ty(Vec::new())),
            });
            witnesses.requirements.push(Requirement {
                left: SwiftType::named(glue, &[]).member("Value", Vec::new()),
                relation: Relation::Same,
                right: self.swift_type(&projected.projection, Some(span))?,
            });
        }
        Some(())
    }

    /// The glue metatype parameters the item being generated is handed for what its
    /// bounds give.
    pub(crate) fn projected_drop_params(&self) -> Vec<Param> {
        self.projected
            .borrow()
            .iter()
            .filter_map(|projected| match &projected.glue {
                ProjectedGlue::Handed { param, glue } => Some(Param {
                    escaping: true,
                    label: None,
                    name: param.clone(),
                    ty: SwiftType::Metatype(Box::new(SwiftType::named(glue, &[]))),
                    inout: false,
                }),
                ProjectedGlue::Held(_) => None,
            })
            .collect()
    }

    /// The glue type this code is handed for `projected`.
    pub(crate) fn projected_drop_glue(&self, projected: &Type) -> Option<SwiftType> {
        self.projected
            .borrow()
            .iter()
            .find(|held| held.projection == *projected)
            .map(|held| match &held.glue {
                ProjectedGlue::Handed { glue, .. } => SwiftType::named(glue, &[]),
                ProjectedGlue::Held(glue) => glue.clone(),
            })
    }

    /// The glue types a call of an item with `bounds` and `projections` hands it, one for what
    /// each bound gives, by the call's `proofs`: the glue of the type the proof's impl gives, or
    /// the glue type this code was handed for its own bound.
    pub(crate) fn projected_drop_glues<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
        projections: &[ProjectionEquality],
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        Some(
            self.projected_glue_types(bounds, projections, proofs, span)?
                .into_iter()
                .map(Expression::Metatype)
                .collect(),
        )
    }

    /// The glue types of what code with `bounds` and `projections` drops of what its bounds
    /// give, by its `proofs`: of the type the proof's impl gives, or the glue this code holds for
    /// its own bound.
    pub(crate) fn projected_glue_types<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
        projections: &[ProjectionEquality],
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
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
        let mut glues = Vec::new();
        for projected in self.expanded_projected_bounds(bounds, projections) {
            let Some(proof) = witnessed
                .iter()
                .position(|witness| *witness == projected.index)
                .and_then(|position| proofs.get(position))
            else {
                self.error(
                    span,
                    "rydshift: a call with other than a proof of each of its bounds",
                );
                return None;
            };
            let mut proof = *proof;
            for supertrait in &projected.supertraits {
                let Some(inherited) = proof
                    .supertraits
                    .iter()
                    .find(|inherited| inherited.trait_ref.trait_id == *supertrait)
                else {
                    self.error(
                        span,
                        "rydshift: a proof without the proof of a supertrait its bound declares",
                    );
                    return None;
                };
                proof = inherited;
            }
            glues.push(self.given_glue(proof, projected.associated, span)?);
        }
        Some(glues)
    }

    /// The glue type of what the impl `proof` selects gives.
    fn given_glue(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<SwiftType> {
        // The selected witness, rather than the IR's general iterator shape, determines the
        // concrete iterator made by a standard `IntoIterator` impl.
        if matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
            && proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
            && associated == StdAssociatedType::IntoIter
        {
            return Some(Runtime::IntoIteratorGlue.ty(vec![self.witness_type(proof, span)?]));
        }
        // This code's own bound: the glue type it was handed for it.
        if let ProofSource::EnclosingBound { .. } = &proof.source {
            let projected = projection(&proof.trait_ref, associated);
            if let Some(glue) = self.projected_drop_glue(&projected) {
                return Some(glue);
            }
            if let Some(known) = self.known_projection(&projected) {
                return self.drop_glue_type(&known, span);
            }
            self.error(
                span,
                "rydshift: an enclosing bound's projection has neither declared nor known drop glue",
            );
            return None;
        }
        if let ProofSource::AssociatedTypeBound {
            source,
            associated: source_associated,
            bound_index,
            supertraits: _,
        } = &proof.source
            && matches!(source.trait_ref.trait_id, TraitId::User(_))
        {
            return self.associated_projection_glue_type(
                source,
                source_associated,
                *bound_index,
                associated,
                span,
            );
        }
        let given = self.given_type(proof, associated, span)?;
        self.drop_glue_type(&given, span)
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
                    | StdAssociatedType::Residual
                    | StdAssociatedType::Owned => {
                        self.error(
                            span,
                            "rydshift: IntoIterator drop analysis requested an unrelated associated type",
                        );
                        None
                    }
                }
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
                            StdAssociatedType::Target
                            | StdAssociatedType::IntoIter
                            | StdAssociatedType::Err
                            | StdAssociatedType::Error
                            | StdAssociatedType::Hasher
                            | StdAssociatedType::Residual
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
            ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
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
}
