//! What a bound by the standard library's `Iterator`, `Future`, `IntoIterator` or `Try` gives: generic
//! code cannot know what dropping one does, so whoever names the type it gives hands generic code
//! its glue type, as it does for a type parameter. The error of a bound by `FromStr`,
//! `TryFrom` or `TryInto`, what an operator gives and what `IntoIterator` makes, is dropped by the
//! bound's witness, whose protocol has its drop.

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericParamId, Generics, ProjectionEquality, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use self::names::{projected_drop_parameter, projected_glue_name};
use self::proved::declared_by_user;
use crate::SwiftCodegen;
use crate::generics::Witnesses;
use crate::generics::callables::callable;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Relation, Requirement,
    Type as SwiftType,
};
use crate::witnesses::associated::associated_drop;

pub(crate) mod associated;
pub(crate) mod defaults;
mod given;
mod known;
pub(crate) mod names;
mod proved;
mod standard;
mod supertraits;
mod witnesses;

/// What code meets where a proof of a bound does not reach a supertrait the bound declares.
const UNPROVED_SUPERTRAIT: &str =
    "rydshift: a proof without the proof of a supertrait its bound declares";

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
pub(crate) fn given(trait_id: TraitId) -> &'static [StdAssociatedType] {
    match trait_id {
        TraitId::Std(StdTrait::Iterator) => &[StdAssociatedType::Item],
        TraitId::Std(StdTrait::Future) => &[StdAssociatedType::Output],
        TraitId::Std(StdTrait::IntoIterator) => {
            &[StdAssociatedType::IntoIter, StdAssociatedType::Item]
        }
        TraitId::Std(StdTrait::Deref) => &[StdAssociatedType::Target],
        TraitId::Std(StdTrait::ToOwned) => &[StdAssociatedType::Owned],
        TraitId::Std(StdTrait::Index | StdTrait::SliceIndex) => &[StdAssociatedType::Output],
        TraitId::Std(StdTrait::BuildHasher) => &[StdAssociatedType::Hasher],
        TraitId::Std(StdTrait::Try) => &[StdAssociatedType::Output, StdAssociatedType::Residual],
        TraitId::Std(StdTrait::Residual) => &[StdAssociatedType::TryType],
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
/// handed a glue type for: those of a type parameter, or of what a bound of one gives, whose
/// projection no equality fixes, which the resolver would have written as the type it is fixed to.
pub(crate) fn projected_bounds<'bound>(
    bounds: impl Iterator<Item = &'bound TraitRef>,
    projections: &[ProjectionEquality],
) -> Vec<(usize, &'bound TraitRef, StdAssociatedType)> {
    bounds
        .enumerate()
        .filter(|(_, bound)| match &bound.self_ty {
            Type::Parameter(_) => true,
            ty => projected_of(ty).is_some_and(|param| !param.is_self),
        })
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

/// The type parameter `ty` is a projection of, through however many: `P` of `<P::Target as
/// Future>::Output`.
pub(super) fn projected_of(ty: &Type) -> Option<&GenericParamId> {
    let mut projected = ty;
    while let Type::Projection { trait_ref, .. } = projected {
        projected = &trait_ref.self_ty;
    }
    match projected {
        Type::Parameter(param) if projected != ty => Some(param),
        Type::Parameter(_)
        | Type::Unit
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
        | Type::Projection { .. }
        | Type::Host(_) => None,
    }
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
        dropped_by_witness(trait_ref.trait_id, associated) && self.witness_in_scope(trait_ref)
    }

    /// Whether a witness of `trait_ref` is in scope, as a projection of it reads it: a bound of
    /// the item, one of an associated type of the trait object being declared, the proof of a
    /// bound of a value generic code holds as `Any`, or a bound an associated type declares of a
    /// type whose bound has one. Making the witness can need the glue being asked for, so this
    /// asks only whether there is one.
    fn witness_in_scope(&self, trait_ref: &TraitRef) -> bool {
        if self
            .bounds
            .borrow()
            .iter()
            .any(|(_, bound)| bound == trait_ref)
            || self
                .object_member_witnesses
                .borrow()
                .iter()
                .any(|(bound, _)| bound == trait_ref)
        {
            return true;
        }
        if self.erased_member(trait_ref)
            && self
                .erased_proofs
                .borrow()
                .iter()
                .any(|(proof, _)| proof.trait_ref == *trait_ref)
        {
            return true;
        }
        let Type::Projection {
            trait_ref: inner,
            associated,
        } = &trait_ref.self_ty
        else {
            return false;
        };
        self.associated_declaration(inner.trait_id, associated)
            .is_some_and(|declaration| {
                declaration.bounds.iter().any(|bound| {
                    bound.trait_id == trait_ref.trait_id && bound.arguments == trait_ref.arguments
                })
            })
            && self.witness_in_scope(inner)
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
        self.offset_projected_drops(0, bounds, projections)
    }

    /// The same for the bounds of a method's own generics `own`, numbered after the `offset`
    /// bounds of what it is a member of.
    pub(crate) fn own_projected_drops(&self, offset: usize, own: &Generics) -> Vec<Projected> {
        self.offset_projected_drops(offset, own.bounds.iter(), &own.projections)
    }

    fn offset_projected_drops<'bound>(
        &self,
        offset: usize,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        projections: &[ProjectionEquality],
    ) -> Vec<Projected> {
        self.expanded_projected_bounds(bounds, projections)
            .into_iter()
            .map(|projected| {
                let index = offset.saturating_add(projected.index);
                Projected {
                    projection: projection(&projected.trait_ref, projected.associated),
                    glue: ProjectedGlue::Handed {
                        param: projected_drop_parameter(
                            index,
                            projected.associated,
                            projected.occurrence,
                        ),
                        glue: projected_glue_name(
                            index,
                            projected.associated,
                            projected.occurrence,
                        ),
                    },
                }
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
        let projected = self.expanded_projected_bounds(bounds.clone(), projections);
        self.glue_types_of(bounds, projected, proofs, span)
    }

    /// The glue types of each of `projected`, what `bounds` give, by `proofs`, those of the
    /// witnessed bounds in order.
    fn glue_types_of<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        projected: Vec<supertraits::BoundProjection>,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        // The proofs are of the witnessed bounds, in order.
        let witnessed: Vec<usize> = bounds
            .enumerate()
            .filter(|(_, bound)| self.witnessed(bound))
            .map(|(index, _)| index)
            .collect();
        let proofs: Vec<&Proof> = proofs
            .iter()
            .filter(|proof| !callable(proof.trait_ref.trait_id))
            .collect();
        let mut glues = Vec::new();
        for projected in projected {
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
            // What a supertrait of this code's own bound gives, the code was handed the glue of
            // for the bound, of the supertrait at the bound's types.
            let mut enclosing: Option<TraitRef> = None;
            // What a supertrait of a bound an associated type declares gives, the trait that
            // declares it has the glue of.
            let mut declared: Vec<SupertraitStep> = Vec::new();
            for supertrait in &projected.supertraits {
                // A trait object's impl of a supertrait is its vtable's too, which gives what
                // the object's type fixes.
                if let ProofSource::Vtable { .. } = proof.source {
                    break;
                }
                if let ProofSource::EnclosingBound { .. } = proof.source {
                    let bound = enclosing.as_ref().unwrap_or(&proof.trait_ref);
                    let Some((_, inherited)) = self
                        .instantiated_supertraits(bound)
                        .into_iter()
                        .find(|(step, _)| step == supertrait)
                    else {
                        self.error(span, UNPROVED_SUPERTRAIT);
                        return None;
                    };
                    enclosing = Some(inherited);
                    continue;
                }
                if declared_by_user(proof) {
                    declared.push(*supertrait);
                    continue;
                }
                let Some(inherited) = supertrait.proof_of(&proof.supertraits) else {
                    self.error(span, UNPROVED_SUPERTRAIT);
                    return None;
                };
                proof = inherited;
            }
            glues.push(match &enclosing {
                Some(bound) => self.enclosing_glue(bound, projected.associated, span)?,
                None => self.stepped_glue(proof, &declared, projected.associated, span)?,
            });
        }
        Some(glues)
    }

    /// The glue type this code was handed for what its own bound `bound` gives.
    fn enclosing_glue(
        &self,
        bound: &TraitRef,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<SwiftType> {
        let projected = projection(bound, associated);
        if let Some(glue) = self.projected_drop_glue(&projected) {
            return Some(glue);
        }
        if let Some(known) = self.known_projection(&projected) {
            return self.drop_glue_type(&known, span);
        }
        // A bound of the standard library's no glue was handed for, as a protocol's requirement
        // of the standard library's hands none, by the glue its witness drops it by.
        if self.witness_drops(bound, associated) {
            return self.witness_glue_type(bound, associated, span);
        }
        self.error(
            span,
            "rydshift: an enclosing bound's projection has neither declared nor known drop glue",
        );
        None
    }
}
