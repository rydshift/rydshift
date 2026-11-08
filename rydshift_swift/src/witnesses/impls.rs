//! The witness of an impl of the crate's, at the arguments a use names it at, and of one whose methods are handed layouts.

use super::Instantiated;
use crate::SwiftCodegen;
use crate::generics::callables::{ErasedOf, erased};
use crate::swift::Type as SwiftType;
use rydshift_ir::call::Proof;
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
        let glues = self.handed_glues(implementation, types, span)?;
        let erased = erased(&implementation.generics, ErasedOf::Parent);
        let mut arguments = Vec::new();
        for (param, ty) in crate::generics::type_params(&implementation.generics).zip(types) {
            if !erased.iter().any(|known| known.param == param.id) {
                arguments.push(self.swift_type(ty, Some(span))?);
            }
        }
        for witness in witnesses {
            arguments.push(self.witness_type(witness, span)?);
        }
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
}
