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
use super::super::crossed::views::Remade;
use super::super::crossed::{Held, Instantiation, StandIn};
use super::selves::held_glues;
use super::{Callee, Handed};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::items::traits::forwarder::viewed::Crossable;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::yielded;

mod standard;

/// A parameter a call hands a crossed iterator for.
pub(crate) struct Iterated {
    pub(crate) param: GenericParamId,
    /// What the bound names the iterator's item, of the callee's terms.
    item: Type,
    view: View,
    /// The glue that drops the view.
    glue: SwiftType,
    /// Whether the code that hands the view registers what views a new iterator of the caller's.
    remade: Remade,
    /// Each bound of the parameter a view's forwarder meets, with what generic code holds each
    /// member of its trait the forwarder crosses as, where it holds it otherwise than the caller.
    forwarded: Vec<(TraitRef, Vec<Option<SwiftType>>)>,
}

/// The Swift types of the runtime's view of a caller's iterator: the caller's iterator, what it
/// yields, what the callee holds as its items, the view, and the view's witness of `Iterator`.
pub(crate) struct View {
    pub(crate) source: SwiftType,
    pub(crate) source_item: SwiftType,
    pub(crate) item: SwiftType,
    pub(crate) held: SwiftType,
    pub(crate) witness: SwiftType,
}

impl View {
    /// The view of a `source` of `source_item`s, whose items the callee holds as `item`s.
    pub(crate) fn of(source: SwiftType, source_item: SwiftType, item: SwiftType) -> View {
        let held = Runtime::Iter.ty(vec![item.clone()]);
        View {
            source,
            source_item,
            witness: Runtime::IteratingAs.ty(vec![item.clone(), held.clone()]),
            item,
            held,
        }
    }
}

impl Iterated {
    /// How the callee holds a value of the parameter.
    fn stand_in(&self) -> StandIn {
        StandIn {
            param: self.param.clone(),
            held: Held::Iterator {
                item: self.item.clone(),
                remade: self.remade,
            },
            glue: self.glue.clone(),
        }
    }

    pub(crate) fn held(&self) -> &SwiftType {
        &self.view.held
    }

    pub(crate) fn glue(&self) -> &SwiftType {
        &self.glue
    }
}

/// Whether the view's witness of `trait_id` is one of the runtime's that reaches the iterator the
/// view crosses: of the iterator traits, `Clone` and `Debug`.
fn crosses_through(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(
            StdTrait::Iterator
                | StdTrait::DoubleEndedIterator
                | StdTrait::ExactSizeIterator
                | StdTrait::Clone
                | StdTrait::Fmt(FmtTrait::Debug)
        )
    )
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
            let view = View::of(
                self.swift_type(&handed, Some(span))?,
                self.swift_type(&instantiation.instantiated(item), Some(span))?,
                item_held,
            );
            // The witness of a bound that makes a new iterator of the caller's, or that a trait of
            // the crate's meets by the caller's impl, views what the code handing the view
            // registers.
            let mut remade = Remade::Never;
            let mut forwarded = Vec::new();
            for viewed in generics
                .iter()
                .flat_map(|held| &held.bounds)
                .filter(|viewed| viewed.self_ty == Type::Parameter(param.clone()))
            {
                if crosses_through(viewed.trait_id)
                    || standard::standard_view(viewed.trait_id)
                    || !self.witnessed(viewed)
                {
                    continue;
                }
                remade = Remade::Registered;
                let seen = self.seen_members(viewed, generics, (instantiation, &view), span)?;
                forwarded.push((viewed.clone(), seen));
            }
            iterated.push(Iterated {
                param,
                item: item.clone(),
                glue: Runtime::IteratedGlue.ty(vec![view.witness.clone()]),
                view,
                remade,
                forwarded,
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

    /// What generic code holds each member of `bound`'s trait a view's forwarder crosses as,
    /// where `bound`, a bound of a parameter handed `view`, names it otherwise than the caller
    /// holds it: the view itself, or the callee's type of what the bound hands it or fixes it at.
    /// None for a bound of the standard library's.
    fn seen_members(
        &self,
        bound: &TraitRef,
        generics: &[&Generics],
        (instantiation, view): (&Instantiation, &View),
        span: SpanId,
    ) -> Option<Vec<Option<SwiftType>>> {
        let TraitId::User(symbol) = bound.trait_id else {
            return Some(Vec::new());
        };
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(span, "rydshift: a trait the crate does not have");
            return None;
        };
        let names_view = |ty: &Type| {
            let mut named = Vec::new();
            ty.collect_parameters(&mut named);
            named
                .iter()
                .any(|parameter| Type::Parameter((*parameter).clone()) == bound.self_ty)
        };
        let crosses = |ty: &Type| names_view(ty) || self.held_otherwise(ty, instantiation);
        let seen_of = |ty: &Type| -> Option<Option<SwiftType>> {
            if !crosses(ty) {
                return Some(None);
            }
            if *ty == bound.self_ty {
                return Some(Some(view.held.clone()));
            }
            if names_view(ty) {
                return self.unsupported(
                    Some(span),
                    "a bound of a trait of the crate's that names a type parameter generic code takes an iterator of a closure for inside another type",
                );
            }
            Some(Some(self.callee_type(ty, instantiation, span)?))
        };
        let fixed: Vec<(&AssociatedTypeId, &Type)> = generics
            .iter()
            .flat_map(|held| &held.projections)
            .filter_map(|equality| {
                if let Type::Projection {
                    trait_ref,
                    associated,
                } = &equality.projection
                    && **trait_ref == *bound
                {
                    Some((associated, &equality.value))
                } else {
                    None
                }
            })
            .collect();
        let crossable = self.view_crossed_members(trait_item);
        let crossed_parameter = |position: usize| {
            crossable
                .iter()
                .any(|(_, member)| matches!(member, Crossable::Parameter(at, _) if *at == position))
        };
        let crossed_associated = |id: &AssociatedTypeId| {
            crossable
                .iter()
                .any(|(_, member)| matches!(member, Crossable::Associated(known) if known == id))
        };
        let bounded = bound
            .arguments
            .iter()
            .enumerate()
            .any(|(position, argument)| crosses(argument) && !crossed_parameter(position))
            || fixed
                .iter()
                .any(|(id, value)| crosses(value) && !crossed_associated(id));
        if bounded {
            return self.unsupported(
                Some(span),
                "a bound of a trait of the crate's that hands what generic code holds otherwise than the caller to a type parameter or an associated type the trait bounds, of a type parameter generic code takes an iterator of a closure for",
            );
        }
        let mut seen = Vec::new();
        for (_, member) in &crossable {
            seen.push(match member {
                Crossable::Parameter(position, _) => match bound.arguments.get(*position) {
                    Some(argument) => seen_of(argument)?,
                    None => None,
                },
                Crossable::Associated(id) => match fixed.iter().find(|(known, _)| *known == id) {
                    Some((_, value)) => seen_of(value)?,
                    None => None,
                },
            });
        }
        Some(seen)
    }

    /// The witness at the view of `bound`, a bound of a parameter handed a view among
    /// `iterated`, of which `caller` is the caller's iterator's own. None where `bound` is of no
    /// such parameter.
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
        let seen = crossed
            .forwarded
            .iter()
            .find(|(forwarded, _)| forwarded == bound)
            .map_or(&[][..], |(_, seen)| seen.as_slice());
        self.crossed_view_witness(&crossed.view, bound, caller, seen, span)
            .map(Some)
    }

    /// The witness at `view` of `bound`, of which `caller` is the caller's iterator's own: the
    /// view steps, steps from the back and asks its length through the iterator it crosses,
    /// clones and writes itself by that iterator's impl, is made as a view of a new one the
    /// caller's impl makes, meets the standard library's other traits as `standard.rs` says, and
    /// a trait of the crate's by the caller's impl through the module's forwarder.
    pub(crate) fn crossed_view_witness(
        &self,
        view: &View,
        bound: &TraitRef,
        caller: &SwiftType,
        seen: &[Option<SwiftType>],
        span: SpanId,
    ) -> Option<SwiftType> {
        let sides = || vec![view.source_item.clone(), view.item.clone(), caller.clone()];
        let viewing = || vec![view.item.clone(), view.held.clone()];
        Some(match bound.trait_id {
            TraitId::Std(StdTrait::Iterator) => view.witness.clone(),
            TraitId::Std(StdTrait::DoubleEndedIterator) => Runtime::BackIteratingAs.ty(viewing()),
            TraitId::Std(StdTrait::ExactSizeIterator) => Runtime::ExactIteratingAs.ty(viewing()),
            TraitId::Std(StdTrait::Clone) => Runtime::Viewed(Viewed::CrossedClone).ty(sides()),
            TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) => {
                Runtime::Viewed(Viewed::CrossedDebug).ty(sides())
            }
            TraitId::Std(StdTrait::Default) => Runtime::Viewed(Viewed::CrossedDefault).ty(vec![
                caller.clone(),
                view.source.clone(),
                view.item.clone(),
            ]),
            TraitId::User(symbol) => {
                self.view_forwarder(symbol, caller.clone(), view, seen, span)?
            }
            TraitId::Std(standard) => {
                self.standard_view_witness(view, (standard, bound), caller, span)?
            }
        })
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
        let generics: Vec<&Generics> = callee.parent.into_iter().chain([callee.own]).collect();
        self.registered_views(&instantiation, (&generics, callee.proofs), span, out)?;
        let held = held_glues(&instantiation);
        let mut handed =
            self.crossed_arguments(values, argument_types, callee, instantiation, span, out)?;
        handed.iterated = iterated;
        handed.held = held;
        handed.named_at = named_at;
        Some(handed)
    }
}
