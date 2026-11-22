//! A type parameter of generic code a call instantiates at a type whose impl of one of the
//! parameter's bounds has a witness instantiated at a crossed iterator (`iterated.rs`): the
//! callee holds a value of it as that impl holds its `Self`, each of the impl's parameters handed
//! a crossed iterator as that iterator, and the call hands the glue of what the callee holds.

use rydshift_ir::call::ProofSource;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::crossed::{Held, Instantiation, StandIn};
use super::Callee;
use crate::SwiftCodegen;
use crate::drops::glues::drop_glue_parameter;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::parameter;

/// Each type parameter `instantiation` holds as another type, with the glue of what it holds.
pub(super) fn held_glues(instantiation: &Instantiation) -> Vec<(GenericParamId, SwiftType)> {
    instantiation
        .stand_ins
        .iter()
        .map(|stand_in| (stand_in.param.clone(), stand_in.glue.clone()))
        .collect()
}

impl SwiftCodegen<'_> {
    /// Each type parameter of `callee` that `instantiation` instantiates at a type whose impl
    /// of one of the parameter's bounds, by the call's proofs, has a witness instantiated at a
    /// crossed iterator: held as that impl holds its `Self`.
    pub(super) fn impl_selves(
        &self,
        callee: &Callee<'_>,
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<Vec<StandIn>> {
        let mut selves: Vec<StandIn> = Vec::new();
        let bounds = callee
            .parent
            .into_iter()
            .chain([callee.own])
            .flat_map(|generics| &generics.bounds);
        for bound in bounds {
            let Type::Parameter(param) = &bound.self_ty else {
                continue;
            };
            if param.is_self
                || instantiation
                    .erased
                    .iter()
                    .any(|erased| erased.param == *param)
                || selves.iter().any(|known| known.param == *param)
            {
                continue;
            }
            let handed = instantiation.instantiated(&bound.self_ty);
            let Some(proof) = callee.proofs.iter().find(|proof| {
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
            let Some((within, iterated)) =
                self.impl_instantiation(implementation, &proof.type_arguments, span)?
            else {
                continue;
            };
            if iterated.is_empty() {
                continue;
            }
            let glue = self.held_glue(&implementation.self_ty, &within, span)?;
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

    /// The glue of a value of `declared`, of `within`'s terms, as the callee holds it: the
    /// module's enum of it, generic at each parameter it names, at what the callee holds each
    /// as and its glue.
    fn held_glue(
        &self,
        declared: &Type,
        within: &Instantiation,
        span: SpanId,
    ) -> Option<SwiftType> {
        let mut named = Vec::new();
        declared.collect_parameters(&mut named);
        let mut params: Vec<GenericParamId> = Vec::new();
        for param in named {
            if !params.contains(&param) {
                params.push(param);
            }
        }
        let mut arguments = Vec::new();
        for param in &params {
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
                    | SwiftType::Existential(_)
                    | SwiftType::Opaque(_)
                    | SwiftType::Member { .. } => Runtime::NoGlue.ty(vec![held.clone()]),
                }
            } else {
                self.drop_glue_type(&within.instantiated(&ty), span)?
            };
            arguments.push(held);
            arguments.push(glue);
        }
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
        let glued = self.has_glue(declared, span).and_then(|runs| {
            if runs {
                self.drop_glue_type(declared, span).map(Some)
            } else {
                Some(None)
            }
        });
        self.dropping.replace(outer_dropping);
        self.erased.replace(outer_erased);
        self.renamed.replace(outer_renamed);
        self.held_glues.replace(outer_held);
        match glued? {
            None => Some(Runtime::NoGlue.ty(vec![self.callee_type(declared, within, span)?])),
            Some(SwiftType::Named {
                path,
                arguments: generic,
            }) if generic.len() == arguments.len()
                && generic
                    .iter()
                    .zip(params.iter().flat_map(|param| {
                        [
                            SwiftType::named(&parameter(param), &[]),
                            drop_glue_parameter(param),
                        ]
                    }))
                    .all(|(given, expected)| *given == expected) =>
            {
                Some(SwiftType::Named { path, arguments })
            }
            Some(_) => self.unsupported(
                Some(span),
                "the glue of a value generic code holds as an impl holds its `Self`, of a type that names what a bound gives",
            ),
        }
    }
}
