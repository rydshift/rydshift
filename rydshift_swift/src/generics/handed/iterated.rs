//! A type parameter that generic code, a function, an impl or a trait, bounds as an iterator of
//! what it takes as a function, `I: Iterator<Item = F>`, handed an iterator of the standard
//! library's of what the caller holds otherwise: the iterator crosses as one of its class of the
//! runtime's, of items crossed as they are given (`crossed/iterators.rs`), and the witness of the
//! bound and the glue of the parameter the call hands, or an impl's witness is instantiated at,
//! are that class's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId, Generics, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::callables::{ErasedAs, ErasedOf, erased};
use super::super::crossed::{Held, Instantiation, StandIn};
use super::selves::held_glues;
use super::{Callee, Handed};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::yielded;

/// A parameter a call hands a crossed iterator for.
pub(crate) struct Iterated {
    pub(crate) param: GenericParamId,
    /// What the bound names the iterator's item, of the callee's terms.
    item: Type,
    /// The Swift type of the item on each side, of the runtime's view of the caller's iterator,
    /// the witness of the bound of it, and the glue that drops it.
    caller_item: SwiftType,
    item_held: SwiftType,
    held: SwiftType,
    witness: SwiftType,
    glue: SwiftType,
}

impl Iterated {
    /// How the callee holds a value of the parameter.
    fn stand_in(&self) -> StandIn {
        StandIn {
            param: self.param.clone(),
            held: Held::Iterator {
                item: self.item.clone(),
            },
            glue: self.glue.clone(),
        }
    }

    pub(crate) fn held(&self) -> &SwiftType {
        &self.held
    }

    pub(crate) fn glue(&self) -> &SwiftType {
        &self.glue
    }
}

/// The crossed iterator of `iterated` handed for `param`, where one is.
pub(crate) fn iterated_param<'iterated>(
    iterated: &'iterated [Iterated],
    param: &GenericParamId,
) -> Option<&'iterated Iterated> {
    iterated.iter().find(|crossed| crossed.param == *param)
}

/// What `bound`, among the bounds of `generics`, binds the item of, where it bounds a type
/// parameter by `Iterator`.
fn bound_item<'generics>(
    bound: &TraitRef,
    generics: &[&'generics Generics],
) -> Option<(&'generics Type, GenericParamId)> {
    let (TraitId::Std(StdTrait::Iterator), Type::Parameter(param)) =
        (bound.trait_id, &bound.self_ty)
    else {
        return None;
    };
    generics
        .iter()
        .flat_map(|held| &held.projections)
        .find(|equality| {
            matches!(&equality.projection, Type::Projection { trait_ref, associated }
                if trait_ref.trait_id == bound.trait_id
                    && trait_ref.self_ty == bound.self_ty
                    && *associated == AssociatedTypeId::Std(StdAssociatedType::Item))
        })
        .map(|equality| (&equality.value, param.clone()))
}

impl SwiftCodegen<'_> {
    /// Each type parameter of `generics`, the generics of what a call or an impl's witness is
    /// instantiated at, that they bound as an iterator of what `instantiation` holds otherwise,
    /// where it hands an iterator of the standard library's for it.
    pub(super) fn iterated_params(
        &self,
        generics: &[&Generics],
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<Vec<Iterated>> {
        let mut iterated = Vec::new();
        for bound in generics.iter().flat_map(|held| &held.bounds) {
            let Some((item, param)) = bound_item(bound, generics) else {
                continue;
            };
            if iterated_param(&iterated, &param).is_some()
                || !self.held_otherwise(item, instantiation)
            {
                continue;
            }
            let handed = instantiation.instantiated(&Type::Parameter(param.clone()));
            if !matches!(handed, Type::Std(..))
                || yielded(&handed).is_none()
                || self.iterator_class(&handed).is_none()
            {
                continue;
            }
            // The runtime's view of the caller's iterator, of each item crossed as it is given.
            let item_held = self.callee_type(item, instantiation, span)?;
            let held = Runtime::Iter.ty(vec![item_held.clone()]);
            let witness = Runtime::IteratingAs.ty(vec![item_held.clone(), held.clone()]);
            iterated.push(Iterated {
                param,
                item: item.clone(),
                caller_item: self.swift_type(&instantiation.instantiated(item), Some(span))?,
                item_held: item_held.clone(),
                held,
                glue: Runtime::IteratedGlue.ty(vec![witness.clone()]),
                witness,
            });
        }
        Some(iterated)
    }

    /// Each type parameter of `implementation` its witness, at `types`, is instantiated at a
    /// crossed iterator for, as a call of the impl's methods hands one.
    pub(crate) fn impl_iterated(
        &self,
        implementation: &Impl,
        types: &[Type],
        span: SpanId,
    ) -> Option<Vec<Iterated>> {
        Some(
            self.impl_instantiation(implementation, types, span)?
                .map(|(_, iterated)| iterated)
                .unwrap_or_default(),
        )
    }

    /// What `implementation`, at `types`, is instantiated at where it takes a parameter as a
    /// function, each parameter its witness is instantiated at a crossed iterator for held as
    /// that iterator, and those parameters: none where it takes none as a function.
    pub(crate) fn impl_instantiation(
        &self,
        implementation: &Impl,
        types: &[Type],
        span: SpanId,
    ) -> Option<Option<(Instantiation, Vec<Iterated>)>> {
        let functions = erased(&implementation.generics, ErasedOf::Parent);
        if functions.is_empty() {
            return Some(None);
        }
        let mut instantiation = Instantiation {
            owning: functions
                .iter()
                .filter(|function| function.held == ErasedAs::Owning)
                .map(|function| function.param.clone())
                .collect(),
            erased: functions,
            asserted: Vec::new(),
            params: implementation.generics.params.clone(),
            arguments: types.to_vec(),
            programs: Vec::new(),
            stand_ins: Vec::new(),
            normalized: Vec::new(),
        };
        let iterated = self.iterated_params(&[&implementation.generics], &instantiation, span)?;
        instantiation.stand_ins = iterated.iter().map(Iterated::stand_in).collect();
        Some(Some((instantiation, iterated)))
    }

    /// The witness at the view of `bound`, a bound of a parameter handed a view among
    /// `iterated`, of which `caller` is the caller's iterator's own: the view steps, steps from
    /// the back and asks its length through the iterator it crosses, and clones and writes itself
    /// by that iterator's impl. None where `bound` is of no such parameter.
    pub(crate) fn crossing_view_witness(
        &self,
        iterated: &[Iterated],
        bound: &TraitRef,
        caller: &SwiftType,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Parameter(param) = &bound.self_ty else {
            return Some(None);
        };
        let Some(crossed) = iterated_param(iterated, param) else {
            return Some(None);
        };
        let sides = || {
            vec![
                crossed.caller_item.clone(),
                crossed.item_held.clone(),
                caller.clone(),
            ]
        };
        let viewing = || vec![crossed.item_held.clone(), crossed.held.clone()];
        Some(Some(match bound.trait_id {
            TraitId::Std(StdTrait::Iterator) => crossed.witness.clone(),
            TraitId::Std(StdTrait::DoubleEndedIterator) => Runtime::BackIteratingAs.ty(viewing()),
            TraitId::Std(StdTrait::ExactSizeIterator) => Runtime::ExactIteratingAs.ty(viewing()),
            TraitId::Std(StdTrait::Clone) => Runtime::Viewed(Viewed::CrossedClone).ty(sides()),
            TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) => {
                Runtime::Viewed(Viewed::CrossedDebug).ty(sides())
            }
            TraitId::Std(_) | TraitId::User(_) => {
                return self.unsupported(
                    Some(span),
                    "a bound beside `Iterator`, `DoubleEndedIterator`, `ExactSizeIterator`, `Clone` and `Debug` of a type parameter generic code takes an iterator of a closure for",
                );
            }
        }))
    }

    /// `witnesses`, those a call hands for `bounds`, each at the view where it is of a parameter
    /// handed one among `iterated`.
    pub(crate) fn crossed_iterator_witnesses(
        &self,
        iterated: &[Iterated],
        bounds: &[&TraitRef],
        witnesses: &mut [SwiftExpression],
        span: SpanId,
    ) -> Option<()> {
        let handed = bounds
            .iter()
            .filter(|bound| self.proof_bearing(bound) && self.witnessed(bound));
        for (position, bound) in handed.enumerate() {
            let Some(SwiftExpression::Metatype(caller)) = witnesses.get(position) else {
                continue;
            };
            if let Some(viewed) = self.crossing_view_witness(iterated, bound, caller, span)?
                && let Some(witness) = witnesses.get_mut(position)
            {
                *witness = SwiftExpression::Metatype(viewed);
            }
        }
        Some(())
    }

    /// `glues`, those a call hands for `params` held to `bounds`, each of `held`, a parameter the
    /// callee holds as another type and its glue, where it is of one, which `param_of` names a
    /// parameter of `params` of.
    pub(crate) fn crossed_iterator_glues<'param, 'bound>(
        &self,
        held: &[(GenericParamId, SwiftType)],
        params: impl Iterator<Item = &'param GenericParam>,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
        param_of: impl Fn(&GenericParamId) -> Option<GenericParamId>,
        glues: &mut [SwiftExpression],
    ) {
        for (position, param) in self.dropped_params(params, bounds).into_iter().enumerate() {
            let Some((_, crossed)) = held
                .iter()
                .find(|(held_param, _)| param_of(held_param).as_ref() == Some(&param.id))
            else {
                continue;
            };
            if let Some(glue) = glues.get_mut(position) {
                *glue = SwiftExpression::Metatype(crossed.clone());
            }
        }
    }
}

impl Lowering<'_, '_> {
    /// `values`, of `argument_types`, crossed to `callee` as `instantiation` makes them, where
    /// it hands the runtime's view of an iterator for each parameter of `iterated`.
    pub(super) fn iterated_arguments(
        &mut self,
        values: &mut [SwiftExpression],
        argument_types: &[&Type],
        callee: &Callee<'_>,
        handed: (Instantiation, Vec<Iterated>),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Handed> {
        let (mut instantiation, iterated) = handed;
        instantiation
            .stand_ins
            .extend(iterated.iter().map(Iterated::stand_in));
        let named_at = match callee.named_at.filter(|_| !iterated.is_empty()) {
            Some(named_at) => Some(self.module.callee_type(named_at, &instantiation, span)?),
            None => None,
        };
        let held = held_glues(&instantiation);
        let mut handed =
            self.crossed_arguments(values, argument_types, callee, instantiation, span, out)?;
        handed.iterated = iterated;
        handed.held = held;
        handed.named_at = named_at;
        Some(handed)
    }
}
