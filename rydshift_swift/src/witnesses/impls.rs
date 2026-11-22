//! The witness of an impl of the crate's, at the arguments a use names it at, and of one whose methods are handed layouts.

use super::Instantiated;
use crate::SwiftCodegen;
use crate::generics::callables::{ErasedAs, ErasedOf, erased};
use crate::generics::handed::iterated::{Iterated, iterated_param};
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
        // the standard library's, is the crossed iterator a call of its methods hands.
        let iterated = self.impl_iterated(implementation, types, span)?;
        let mut glues = self.handed_glues(implementation, types, span)?;
        for (glue, param) in glues.iter_mut().zip(self.witness_dropped(implementation)) {
            if let Some(crossed) = iterated_param(&iterated, &param.id) {
                *glue = crossed.glue().clone();
            }
        }
        let erased = erased(&implementation.generics, ErasedOf::Parent);
        let mut arguments = Vec::new();
        for (param, ty) in crate::generics::type_params(&implementation.generics).zip(types) {
            if erased.iter().any(|known| known.param == param.id) {
                continue;
            }
            arguments.push(match iterated_param(&iterated, &param.id) {
                Some(crossed) => crossed.held().clone(),
                None => self.swift_type(ty, Some(span))?,
            });
        }
        arguments.extend(
            self.impl_bound_witnesses(implementation, witnesses, &iterated, span)?
                .into_iter()
                .map(|(_, witness)| witness),
        );
        arguments.extend(self.witness_const_kinds(implementation, consts, span)?);
        arguments.extend(layouts);
        arguments.extend(glues);
        arguments.extend(self.projected_glue_types(
            implementation.generics.bounds.iter(),
            &implementation.generics.projections,
            witnesses,
            span,
        )?);
        arguments.extend(self.witness_projection_arguments(implementation, self_type, span)?);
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
        let mut callers = Vec::new();
        for (bound, proof) in witnessed.zip(proofs) {
            let taken = Taken {
                located: matches!(&bound.self_ty, Type::Parameter(param)
                    if erased.iter().any(|known| known.param == *param)),
                callables: !erased.is_empty(),
                owning: &owning,
                programs: &[],
            };
            callers.push((bound, self.proof_witness(bound, proof, &taken, span)?));
        }
        // A bound at a view whose forwarder takes the witness of another bound of the impl's
        // takes it as the impl's witness is instantiated at for that bound.
        let handed = |wanted: &TraitRef| {
            callers
                .iter()
                .find(|(bound, _)| *bound == wanted)
                .map(|(_, caller)| caller.clone())
        };
        let mut witnesses = Vec::new();
        for (bound, caller) in &callers {
            let witness = self
                .crossing_view_witness(iterated, (bound, caller), &handed, span)?
                .unwrap_or_else(|| caller.clone());
            witnesses.push((*bound, witness));
        }
        Some(witnesses)
    }
}
