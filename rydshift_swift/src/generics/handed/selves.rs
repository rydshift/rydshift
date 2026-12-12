//! A type parameter of generic code a call instantiates at a type whose impl of one of the
//! parameter's bounds holds its `Self` otherwise than the caller: one that holds a callable the
//! impl takes as a function, or an iterator whose witness is a crossed one's (`iterated.rs`). The
//! callee holds a value of it as that impl does, and the call hands the glue of what it holds.

use std::cell::Cell;

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::generics::{GenericArgument, GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::super::crossed::{Held, Instantiation, StandIn};
use super::iterated::Iterated;
use super::{Callee, callee_bounds, selecting};
use crate::SwiftCodegen;
use crate::drops::glues::{glue_shape, projected_parameter};
use crate::items::traits::erased_associated::erased_value;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::parameter;
use crate::types::substituted::substituted;

/// Whether an impl may hold a value of `ty` otherwise than its caller: one that holds a callable,
/// a `&mut` or what a trait's impl gives.
fn may_differ(ty: &Type) -> bool {
    let differs = Cell::new(false);
    ty.replaced(&|part| {
        if matches!(
            part,
            Type::Function { .. } | Type::Reference { mutable: true, .. } | Type::Projection { .. }
        ) {
            differs.set(true);
        }
        None
    });
    differs.get()
}

/// The proof of `target` among `proof` and the proofs of its supertraits, as an impl proves a
/// trait a bound of it reaches.
fn proved<'proof>(proof: &'proof Proof, target: &TraitRef) -> Option<&'proof Proof> {
    if proof.trait_ref.trait_id == target.trait_id {
        return Some(proof);
    }
    proof
        .supertraits
        .iter()
        .find_map(|supertrait| proved(supertrait, target))
}

/// The proof of `target` itself among `proof` and the proofs it stands on, of its supertraits and
/// of its impl's bounds: each selects the one impl of `target` there is.
fn proved_as<'proof>(proof: &'proof Proof, target: &TraitRef) -> Option<&'proof Proof> {
    if proof.trait_ref == *target {
        return Some(proof);
    }
    proof
        .supertraits
        .iter()
        .chain(proof.nested.iter())
        .find_map(|inner| proved_as(inner, target))
}

/// Each type parameter `instantiation` holds as another type, with the glue of what it holds.
pub(super) fn held_glues(instantiation: &Instantiation) -> Vec<(GenericParamId, SwiftType)> {
    instantiation
        .stand_ins
        .iter()
        .map(|stand_in| (stand_in.param.clone(), stand_in.glue.clone()))
        .collect()
}

/// Each projection with the type it is known as.
type Normalized = Vec<(Type, Type)>;

impl SwiftCodegen<'_> {
    /// Each type parameter of `callee` that the impl of one of its bounds, by the call's proofs,
    /// holds its `Self` as another type for (`parameter_selves`).
    pub(super) fn impl_selves(
        &self,
        callee: &Callee<'_>,
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<Vec<StandIn>> {
        let bounds: Vec<TraitRef> = callee_bounds(callee).cloned().collect();
        self.parameter_selves(&bounds, selecting(callee), instantiation, span)
    }

    /// Each type parameter `bounds` hold that `instantiation` instantiates at a type whose impl of
    /// one of them, among `proofs`, holds its `Self` otherwise than the caller holds that type: a
    /// callable in it as a function, an iterator as the runtime's view of one, and what another
    /// impl of its own bounds holds otherwise as that impl does.
    pub(super) fn parameter_selves<'proof>(
        &self,
        bounds: &[TraitRef],
        proofs: impl Iterator<Item = &'proof Proof> + Clone,
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<Vec<StandIn>> {
        let mut selves: Vec<StandIn> = Vec::new();
        for bound in bounds {
            let Type::Parameter(param) = &bound.self_ty else {
                continue;
            };
            if instantiation
                .erased
                .iter()
                .any(|erased| erased.param == *param)
                || selves.iter().any(|known| known.param == *param)
            {
                continue;
            }
            let handed = instantiation.instantiated(&bound.self_ty);
            if !may_differ(&handed) {
                continue;
            }
            let Some(proof) = proofs.clone().find(|proof| {
                proof.trait_ref.trait_id == bound.trait_id && proof.trait_ref.self_ty == handed
            }) else {
                continue;
            };
            let ProofSource::Local(symbol) = proof.source else {
                continue;
            };
            let Some(implementation) = self.context.index.implementation(symbol) else {
                continue;
            };
            let Some((within, iterated)) = self.impl_instantiation(
                implementation,
                (&proof.type_arguments, &proof.nested),
                span,
            )?
            else {
                continue;
            };
            if iterated.is_empty() && !self.held_otherwise(&implementation.self_ty, &within) {
                continue;
            }
            let glue = self.held_glue(implementation, (proof, &iterated), &within, span)?;
            selves.push(StandIn {
                param: param.clone(),
                held: Held::Impl {
                    declared: implementation.self_ty.clone(),
                    within: Box::new(within),
                },
                glue,
            });
        }
        Some(selves)
    }

    /// The glue of a value of `implementation`'s `Self`, of `within`'s terms, as the callee
    /// holds it: the module's enum of it, generic at each parameter and projection it names, at
    /// what the callee holds each as and its glue, and at each constant of the impl's. A projection is the associated type of the
    /// witness the impl's witness is instantiated at for its bound, by `proofs`, which a
    /// parameter among `iterated` is a view's.
    fn held_glue(
        &self,
        implementation: &Impl,
        (proof, iterated): (&Proof, &[Iterated]),
        within: &Instantiation,
        span: SpanId,
    ) -> Option<SwiftType> {
        let proofs = &proof.nested;
        let declared = &implementation.self_ty;
        let (shape, projections, params) = glue_shape(declared);
        // The impl's constants are the caller's, as the proof gives them.
        let shape = shape.with_arguments(&|parameter| {
            implementation
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                .position(|param| param.id == *parameter)
                .and_then(|position| proof.const_arguments.get(position))
                .cloned()
                .map(GenericArgument::Const)
        });
        let mut constants = Vec::new();
        let shape = shape.with_constants_handed(&mut constants);
        let witnesses = self.impl_bound_witnesses(implementation, proofs, iterated, span)?;
        let mut arguments = Vec::new();
        for param in &params {
            let projected = projections
                .iter()
                .enumerate()
                .find(|(position, _)| projected_parameter(*position) == *param);
            let (held, glue) = match projected {
                Some((_, projection)) => {
                    self.projected_held(projection, (proofs, &witnesses), span)?
                }
                None => self.parameter_held(param, within, span)?,
            };
            arguments.push(held);
            arguments.push(glue);
        }
        arguments.extend(self.glue_constant_kinds(&constants, span)?);
        // The module's enum, reached where each parameter is one the code drops by a glue of its
        // own, so the enum is generic at each.
        let outer_dropping = self.dropping.replace(
            params
                .iter()
                .map(|param| (param.clone(), parameter(param)))
                .collect(),
        );
        let outer_erased = self.erased.take();
        let outer_renamed = self.renamed.take();
        let outer_held = self.held_glues.take();
        let path = self.has_glue(&shape, span).and_then(|runs| {
            if runs {
                self.glue_enum(&shape, (&params, &constants), span)
                    .map(Some)
            } else {
                Some(None)
            }
        });
        self.dropping.replace(outer_dropping);
        self.erased.replace(outer_erased);
        self.renamed.replace(outer_renamed);
        self.held_glues.replace(outer_held);
        match path? {
            Some(path) => Some(SwiftType::Named { path, arguments }),
            None => Some(Runtime::NoGlue.ty(vec![self.callee_type(declared, within, span)?])),
        }
    }

    /// What the callee holds a value of `param`, of `within`'s terms, as, and its glue.
    pub(super) fn parameter_held(
        &self,
        param: &GenericParamId,
        within: &Instantiation,
        span: SpanId,
    ) -> Option<(SwiftType, SwiftType)> {
        let ty = Type::Parameter(param.clone());
        let held = self.callee_type(&ty, within, span)?;
        let glue = if let Some(stand_in) = within
            .stand_ins
            .iter()
            .find(|stand_in| stand_in.param == *param)
        {
            stand_in.glue.clone()
        } else if within.erased.iter().any(|erased| erased.param == *param) {
            match &held {
                SwiftType::Named { arguments, .. } if within.owning.contains(param) => {
                    Runtime::OwningGlue.ty(arguments.clone())
                }
                SwiftType::Named { .. }
                | SwiftType::Tuple(_)
                | SwiftType::Metatype(_)
                | SwiftType::Function { .. }
                | SwiftType::Conforming
                | SwiftType::Any
                | SwiftType::Existential(_)
                | SwiftType::Opaque(_)
                | SwiftType::Member { .. } => Runtime::NoGlue.ty(vec![held.clone()]),
            }
        } else {
            self.drop_glue_type(&within.instantiated(&ty), span)?
        };
        Some((held, glue))
    }

    /// What the callee holds a value of `projection`, of an impl's terms, as, and its glue: the
    /// associated type of the witness the impl's witness is instantiated at for the bound that
    /// proves it, one of `witnesses`, by the proof of it among `proofs`, and what that impl's
    /// glue of it is.
    pub(crate) fn projected_held(
        &self,
        projection: &Type,
        (proofs, witnesses): (&[Proof], &[(&TraitRef, SwiftType)]),
        span: SpanId,
    ) -> Option<(SwiftType, SwiftType)> {
        let Type::Projection {
            trait_ref,
            associated,
        } = projection
        else {
            self.error(span, "rydshift: a projection of a type's glue that is none");
            return None;
        };
        // A projection of an associated type generic over parameters of its own names their
        // arguments after the trait's, which no bound names.
        let erased = self.erased_projection(trait_ref, associated);
        let target = erased
            .as_ref()
            .map_or(trait_ref.as_ref(), |(_, trait_only, _)| trait_only);
        // The bound that proves it, itself or through its supertraits.
        let found = witnesses
            .iter()
            .zip(proofs)
            .find_map(|((bound, witness), proof)| {
                let witness =
                    self.user_supertrait_witness(bound, target, witness.clone(), &mut Vec::new())?;
                Some((witness, proved(proof, trait_ref)?))
            });
        let Some((witness, proof)) = found else {
            self.error(
                span,
                "rydshift: a projection a type's glue names that no bound of its impl proves",
            );
            return None;
        };
        let Some(name) = self.associated_name(associated) else {
            self.error(
                span,
                "rydshift: an associated type of a trait of the crate's the symbol table does not name",
            );
            return None;
        };
        // A value of an associated type generic over parameters of its own is `Any`, dropped by
        // the glue the impl's witness gives at the arguments the projection gives it.
        if let Some((_, _, own)) = erased {
            let glue = self.erased_glue_of(trait_ref.trait_id, associated, witness, &own, span)?;
            return Some((erased_value(), glue));
        }
        let held = witness.clone().member(&name, Vec::new());
        let glue = match associated {
            AssociatedTypeId::Std(standard) => self.given_glue(proof, *standard, span)?,
            AssociatedTypeId::User(_) => {
                self.witnessed_associated_glue(trait_ref.trait_id, associated, witness, span)?
            }
        };
        Some((held, glue))
    }

    /// Each projection of an associated type of the crate's that `declared`, the callee's types,
    /// names, as `instantiation` instantiates it, with the type the impl of the crate's one of
    /// `proofs` selects gives: what a call of an impl's method knows of what the impl's `Self`
    /// names of its bounds, which the caller has no bound of. A projection the caller's own
    /// bound proves stays the caller's projection, and one of the standard library's is known
    /// where it is met.
    pub(in crate::generics) fn selected_normalized<'declared>(
        &self,
        declared: impl Iterator<Item = &'declared Type>,
        instantiation: &Instantiation,
        proofs: impl Iterator<Item = &'declared Proof> + Clone,
        span: SpanId,
    ) -> Option<(Normalized, Normalized)> {
        let mut projections: Vec<Type> = Vec::new();
        for ty in declared {
            let (_, named, _) = glue_shape(ty);
            for projection in named {
                if !projections.contains(&projection) {
                    projections.push(projection);
                }
            }
        }
        let mut normalized = Vec::new();
        let mut held = Vec::new();
        for projection in &projections {
            let Type::Projection {
                trait_ref,
                associated,
            } = projection
            else {
                continue;
            };
            // One generic over parameters of its own is held erased (`crossed/erased.rs`).
            if self.erased_projection(trait_ref, associated).is_some() {
                continue;
            }
            let instantiated =
                substituted(projection, &instantiation.params, &instantiation.arguments);
            let Type::Projection { trait_ref: at, .. } = &instantiated else {
                continue;
            };
            let selected = proofs
                .clone()
                .find_map(|proof| proved_as(proof, at.as_ref()));
            if let Some(selected) = selected
                && let ProofSource::Local(symbol) = selected.source
            {
                let known = self.given_projection(selected, &instantiated, span)?;
                normalized.push((instantiated, known));
                if let Some(value) = self.declared_associated(symbol, trait_ref, associated) {
                    held.push((projection.clone(), value));
                }
            }
        }
        Some((normalized, held))
    }

    /// What the impl `symbol` gives as `associated` of `trait_ref`, as the callee writes it: the
    /// impl's type at the callee's arguments of the trait, each of the impl's parameters the one
    /// the trait takes in its place. None where the impl's trait takes a parameter otherwise.
    fn declared_associated(
        &self,
        symbol: SymbolId,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Option<Type> {
        let implementation = self.context.index.implementation(symbol)?;
        let implemented = implementation.trait_ref.as_ref()?;
        let value = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)?;
        let mut arguments = Vec::new();
        for param in &implementation.generics.params {
            let named = Type::Parameter(param.id.clone());
            let at = std::iter::once((&implemented.self_ty, &trait_ref.self_ty))
                .chain(implemented.types().zip(trait_ref.types()))
                .find(|(own, _)| **own == named)
                .map(|(_, callee)| callee.clone())?;
            arguments.push(at);
        }
        // A type generic over parameters of its own is at the arguments the projection gives
        // them, after its trait's.
        let own_arguments: Vec<GenericArgument> = trait_ref
            .arguments
            .iter()
            .skip(implemented.arguments.len())
            .cloned()
            .collect();
        let at_own = value.ty.with_arguments(&|parameter| {
            value
                .own_params
                .iter()
                .position(|param| param.id == *parameter)
                .and_then(|position| {
                    let argument: Option<&GenericArgument> = own_arguments.get(position);
                    argument.cloned()
                })
        });
        Some(substituted(
            &at_own,
            &implementation.generics.params,
            &arguments,
        ))
    }

    /// Each projection `implementation`'s `Self` names, as `within` instantiates it, with the
    /// type the impl that proves it gives, where the call, by `proofs`, those of the impl's
    /// bounds, selects that impl: a
    /// projection the caller's own bound proves stays the caller's projection.
    pub(crate) fn impl_normalized(
        &self,
        implementation: &Impl,
        proofs: &[Proof],
        within: &Instantiation,
        span: SpanId,
    ) -> Option<Vec<(Type, Type)>> {
        let (_, projections, _) = glue_shape(&implementation.self_ty);
        let witnessed: Vec<&TraitRef> = implementation
            .generics
            .bounds
            .iter()
            .filter(|bound| self.witnessed(bound))
            .collect();
        let mut normalized = Vec::new();
        for projection in &projections {
            let Type::Projection {
                trait_ref,
                associated,
            } = projection
            else {
                continue;
            };
            let found = witnessed.iter().zip(proofs).find_map(|(bound, nested)| {
                (bound.self_ty == trait_ref.self_ty)
                    .then(|| proved(nested, trait_ref))
                    .flatten()
            });
            let Some(selected) = found else {
                continue;
            };
            let known = match (&selected.source, associated) {
                (ProofSource::Local(_), _) => {
                    self.given_projection(selected, &within.instantiated(projection), span)?
                }
                (ProofSource::Standard | ProofSource::Builtin, AssociatedTypeId::Std(standard)) => {
                    self.given_type(selected, *standard, span)?
                }
                (_, _) => continue,
            };
            normalized.push((within.instantiated(projection), known));
        }
        Some(normalized)
    }
}
