//! What a binding is handed where it takes any value that conforms to a protocol of Swift's.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::host::swift::{Conversion, Operand, SwiftCall};
use rydshift_ir::symbol::SymbolId;

use crate::resolve::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The proof of each impl of the crate's by which what `call`, of the binding `def_id` at
    /// `generic_args`, is handed conforms.
    pub(super) fn conformer_proofs(
        &self,
        call: &SwiftCall,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let direct: Vec<SymbolId> = call
            .operands
            .iter()
            .filter_map(|operand| match operand {
                Operand::Receiver(Conversion::Conformer { trait_id })
                | Operand::Argument {
                    conversion: Conversion::Conformer { trait_id },
                    ..
                } => Some(*trait_id),
                Operand::Token
                | Operand::Conformer
                | Operand::Receiver(_)
                | Operand::Argument { .. } => None,
            })
            .collect();
        self.resolver
            .elaborated_trait_refs(def_id, generic_args, span)
            .into_iter()
            .filter(|trait_ref| {
                // What a builder makes, and the platform's own types, conform without an impl of
                // the crate's.
                let of_crate = matches!(
                    self.conforming_type(trait_ref.self_ty()).kind(),
                    TyKind::Adt(adt, _)
                        if self.resolver.is_user(adt.did())
                            && !self.resolver.is_host_type(adt.did())
                );
                of_crate
                    && self
                        .resolver
                        .symbol_of(trait_ref.def_id)
                        .is_some_and(|symbol| direct.contains(&symbol))
            })
            .map(|trait_ref| self.selected_proof(trait_ref, span))
            .collect()
    }

    /// The type behind any reference of `ty`, as the body that gives an `impl Trait` makes it.
    fn conforming_type(&self, ty: Ty<'tcx>) -> Ty<'tcx> {
        self.resolver.revealed_type(ty.peel_refs())
    }

    /// How a value of `ty` crosses where a binding takes any that conforms to the protocol
    /// `trait_id` stands for: one of the crate's, or content its builder makes, as what conforms
    /// for it, and any other as itself.
    pub(super) fn conformer_conversion(&self, ty: Ty<'tcx>, trait_id: SymbolId) -> Conversion {
        match self.conforming_type(ty).kind() {
            TyKind::Adt(adt, _) if self.resolver.is_host_type(adt.did()) => Conversion::Same,
            TyKind::Adt(..) | TyKind::Tuple(_) => Conversion::Conformer { trait_id },
            _ => Conversion::Same,
        }
    }
}
