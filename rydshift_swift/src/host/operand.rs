//! Conversion of a Rust operand handed to an Apple binding.

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::host::swift::Conversion;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::conversion::Handing;
use crate::body::Lowering;
use crate::swift::Expression as SwiftExpression;

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn platform_operand(
        &mut self,
        conversion: &Conversion,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        handing: Handing<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Conversion::Conformer { trait_id } = conversion else {
            return self.platform_value(conversion, value, ty, handing, span);
        };
        let proof = proofs.iter().find(|proof| {
            matches!(proof.trait_ref.trait_id, rydshift_ir::call::TraitId::User(id) if id == *trait_id)
        });
        let Some(proof) = proof else {
            self.module.error(
                span,
                "rydshift: a boxed direct conformer without the proof of its impl",
            );
            return None;
        };
        let boxed = match &proof.source {
            ProofSource::Local(symbol) => self
                .module
                .context
                .index
                .implementation(*symbol)
                .is_some_and(|implementation| self.module.boxes_direct_conformer(implementation)),
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::OpaqueZip => false,
        };
        if !boxed {
            return Some(value);
        }
        Some(
            SwiftExpression::TypeName(
                self.module
                    .witness_type(proof, span)?
                    .member("Box", Vec::new()),
            )
            .call(vec![value]),
        )
    }
}
