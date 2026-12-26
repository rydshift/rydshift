//! The witness of an impl of the crate's, at the arguments a use names it at, and of one whose methods are handed layouts.

use super::Instantiated;
use crate::SwiftCodegen;
use crate::generics::callables::{ErasedAs, ErasedOf, erased};
use crate::generics::crossed::Instantiation;
use crate::generics::handed::iterated::Iterated;
use crate::generics::proofs::Taken;
use crate::swift::Type as SwiftType;
use rydshift_ir::call::Proof;
use rydshift_ir::generics::{GenericParamId, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

impl SwiftCodegen<'_> {
    /// The witness generated for the impl `implementation` of the crate's, at `type_arguments`
    /// and the witnesses `proofs` select for its bounds, where its record is handed no layouts
    /// and it is generic over no constants.
    pub(crate) fn impl_witness(
        &self,
        implementation: &Impl,
        type_arguments: &[Type],
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftType> {
        let layouts = self.witness_layouts(implementation.symbol, None, span)?;
        let instantiated = Instantiated {
            types: type_arguments,
            proofs,
            consts: &[],
            self_type: None,
        };
        self.laid_witness(implementation, instantiated, layouts, span)
    }

    /// The witness generated for the impl `implementation` at what `instantiated` names it at,
    /// and the layouts `layouts` its record is handed.
    pub(crate) fn laid_witness(
        &self,
        implementation: &Impl,
        instantiated: Instantiated<'_>,
        layouts: Vec<SwiftType>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Instantiated {
            types: type_arguments,
            proofs,
            consts,
            self_type,
        } = instantiated;
        let Some(path) = self
            .context
            .index
            .witness(self.context.krate, implementation.symbol)
        else {
            self.error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let parameters = crate::generics::type_params(&implementation.generics).count();
        let bounds = implementation
            .generics
            .bounds
            .iter()
            .filter(|bound| self.witnessed(bound))
            .count();
        let (Some(types), Some(witnesses)) =
            (type_arguments.get(..parameters), proofs.get(..bounds))
        else {
            self.error(
                span,
                "rydshift: an impl of a trait without its parameters or the proofs of its bounds",
            );
            return None;
        };
        // A parameter bound as an iterator of what the impl takes as a function, at an iterator of
        // the standard library's, is the crossed iterator a call of its methods hands, and one
        // whose own impl holds it otherwise than the caller what that impl holds.
        let (within, iterated) = self
            .impl_instantiation(implementation, (types, witnesses), span)?
            .unzip();
        let iterated = iterated.unwrap_or_default();
        let stand_in = |param: &GenericParamId| {
            within
                .as_ref()
                .and_then(|within: &Instantiation| within.stand_in(&Type::Parameter(param.clone())))
        };
        let mut glues = self.handed_glues(implementation, types, span)?;
        let handed: Vec<(&TraitRef, &Proof)> = implementation
            .generics
            .bounds
            .iter()
            .filter(|bound| self.witnessed(bound))
            .zip(witnesses)
            .collect();
        for (glue, param) in glues.iter_mut().zip(self.witness_dropped(implementation)) {
            let argument = crate::generics::type_params(&implementation.generics)
                .zip(types)
                .find_map(|(known, ty)| (known.id == param.id).then_some(ty));
            let generic = Type::Parameter(param.id.clone());
            if let Some(held) = stand_in(&param.id) {
                *glue = held.glue.clone();
            } else if let Some(argument) = argument
                && let Some(formed) = self.formed_cow_glue(&generic, argument, &handed, span)
            {
                *glue = formed?;
            }
        }
        let erased = erased(&implementation.generics, ErasedOf::Parent);
        let mut arguments = Vec::new();
        for (param, ty) in crate::generics::type_params(&implementation.generics).zip(types) {
            if erased.iter().any(|known| known.param == param.id) {
                continue;
            }
            arguments.push(match (&within, stand_in(&param.id)) {
                (Some(within), Some(_)) => {
                    self.callee_type(&Type::Parameter(param.id.clone()), within, span)?
                }
                (_, _) => {
                    let generic = Type::Parameter(param.id.clone());
                    match self.formed_cow_type(&generic, ty, &handed, span) {
                        Some(formed) => {
                            let [_, form] = formed?;
                            form
                        }
                        None => self.swift_type(ty, Some(span))?,
                    }
                }
            });
        }
        let bound_witnesses =
            self.impl_bound_witnesses(implementation, witnesses, &iterated, span)?;
        arguments.extend(bound_witnesses.iter().map(|(_, witness)| witness.clone()));
        arguments.extend(self.witness_const_kinds(implementation, consts, span)?);
        arguments.extend(layouts);
        arguments.extend(glues);
        arguments.extend(self.witness_glue_types(implementation, witnesses, span)?);
        let mut projected = self.witness_projection_arguments(implementation, self_type, span)?;
        // A witness instantiated at what another impl holds otherwise is of the value as the impl holds its
        // `Self`, which holds a value of an associated type generic over parameters of its own as
        // `Any`, dropped by the glue the impl's witness of its bound gives.
        if within.is_some_and(|within| !within.stand_ins.is_empty()) {
            let projections = self.witness_projections(implementation);
            let count = projections.len();
            for (position, projection) in projections.iter().enumerate() {
                let Type::Projection {
                    trait_ref,
                    associated,
                } = projection
                else {
                    continue;
                };
                if self.erased_projection(trait_ref, associated).is_none() {
                    continue;
                }
                let (held, glue) =
                    self.projected_held(projection, (witnesses, &bound_witnesses), span)?;
                if let Some(slot) = projected.get_mut(position) {
                    *slot = held;
                }
                if let Some(slot) = count
                    .checked_add(position)
                    .and_then(|position| projected.get_mut(position))
                {
                    *slot = glue;
                }
            }
        }
        arguments.extend(projected);
        Some(SwiftType::Named { path, arguments })
    }

    /// Each witnessed bound of `implementation` with the witness its witness is instantiated at
    /// for it by `proofs`, in order: a bound of a parameter the impl takes as a function proved of
    /// what it takes it as, as a call of generic code hands it, and one of a parameter handed a
    /// view among `iterated` at the view.
    pub(crate) fn impl_bound_witnesses<'implementation>(
        &self,
        implementation: &'implementation Impl,
        proofs: &[Proof],
        iterated: &[Iterated],
        span: SpanId,
    ) -> Option<Vec<(&'implementation TraitRef, SwiftType)>> {
        let erased = erased(&implementation.generics, ErasedOf::Parent);
        let owning: Vec<GenericParamId> = erased
            .iter()
            .filter(|known| known.held == ErasedAs::Owning)
            .map(|known| known.param.clone())
            .collect();
        let witnessed = implementation
            .generics
            .bounds
            .iter()
            .filter(|bound| self.witnessed(bound));
        let mut proved = Vec::new();
        let mut held = Vec::new();
        for (bound, proof) in witnessed.zip(proofs) {
            let taken = Taken {
                located: matches!(&bound.self_ty, Type::Parameter(param)
                    if erased.iter().any(|known| known.param == *param)),
                callables: !erased.is_empty(),
                owning: &owning,
                programs: &[],
                instantiation: None,
            };
            held.push(self.proof_witness(bound, proof, &taken, span)?);
            proved.push((bound, proof));
        }
        let callers: Vec<Option<SwiftType>> = self
            .tied_witnesses(&proved, held, span)?
            .into_iter()
            .map(Some)
            .collect();
        let handed: Vec<_> = proved
            .into_iter()
            .map(|(bound, proof)| (bound, Some(proof)))
            .collect();
        // A bound at a view whose forwarder takes the witness of another bound of the impl's
        // takes it as the impl's witness is instantiated at for that bound, at the view where
        // that bound is of a parameter handed one.
        let viewed = self.viewed_witnesses(iterated, &handed, &callers, span)?;
        let mut witnesses = Vec::new();
        for (((bound, _), caller), viewed) in handed.into_iter().zip(callers).zip(viewed) {
            if let Some(witness) = viewed.or(caller) {
                witnesses.push((bound, witness));
            }
        }
        Some(witnesses)
    }
}
