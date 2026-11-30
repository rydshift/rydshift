//! Conversion of a Rust operand handed to an Apple binding.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::host::swift::Conversion;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::conversion::Handing;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn platform_operand(
        &mut self,
        conversion: &Conversion,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        handing: Handing<'_>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Conversion::Conformer { trait_id } = conversion else {
            return self.platform_value(conversion, value, ty, handing, span);
        };
        // A value of the crate's is boxed by the proof of its impl, whatever bounds the impl.
        if matches!(ty, Type::Adt(..)) {
            return self.conformer_operand(*trait_id, value, ty, proofs, span, out);
        }
        self.built_operand(*trait_id, value, ty, span, out)
    }

    /// `value`, of a type of the crate's that conforms to the protocol `trait_id` stands for, as
    /// what conforms for it.
    fn conformer_operand(
        &mut self,
        trait_id: SymbolId,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let proof = proofs
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::User(trait_id));
        let Some(proof) = proof else {
            self.module.error(
                span,
                "rydshift: a boxed direct conformer without the proof of its impl",
            );
            return None;
        };
        let implementation = match &proof.source {
            ProofSource::Local(symbol) => self
                .module
                .context
                .index
                .implementation(*symbol)
                .filter(|implementation| self.module.boxes_direct_conformer(implementation)),
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::OpaqueZip => None,
        };
        let Some(implementation) = implementation else {
            return self.built_operand(trait_id, value, ty, span, out);
        };
        let boxed = self
            .module
            .witness_type(proof, span)?
            .member("Box", Vec::new());
        self.boxed_conformer(implementation, boxed, value, ty, span)
    }

    /// `value`, of `ty`, as the builder of the protocol `trait_id` stands for makes it, where the
    /// protocol has one.
    fn built_operand(
        &mut self,
        trait_id: SymbolId,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match self.module.builder_of(TraitId::User(trait_id)) {
            Some(builder) => self.built_value(value, ty, builder, span, out),
            None => Some(value),
        }
    }
}
