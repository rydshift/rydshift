//! An opaque type bounded by protocols of Swift's: a type only the platform knows, which Swift
//! names `some View` and Rust never sees into.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{AliasTyKind, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::host::swift::SwiftPath;
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::std_item::StdTrait;

use crate::resolve::Resolver;
use crate::resolve::paths::std_path;

impl<'tcx> Resolver<'tcx> {
    /// The protocols of Swift's that bound the opaque type `opaque`, where it is bounded by those
    /// alone and the markers: a type only the platform knows, which Swift writes `some P` and Rust
    /// never sees into. `None` where none bounds it, and where a trait of Rust's does too, which
    /// `check_platform_opaque` reports where it is declared.
    pub(in crate::resolve) fn platform_opaque(&self, opaque: DefId) -> Option<Vec<SwiftPath>> {
        let (protocols, others) = self.opaque_bounds(opaque);
        (!protocols.is_empty() && !others).then_some(protocols)
    }

    /// The protocols of Swift's that bound `opaque`, and whether a trait of Rust's bounds it too.
    fn opaque_bounds(&self, opaque: DefId) -> (Vec<SwiftPath>, bool) {
        let tcx = self.tcx;
        let mut protocols = Vec::new();
        let mut others = false;
        for (clause, _) in tcx.explicit_item_bounds(opaque).skip_binder() {
            let Some(trait_clause) = clause.as_trait_clause() else {
                continue;
            };
            let trait_def = trait_clause.skip_binder().def_id();
            match self.conformance_of(trait_def) {
                Some((protocol, ConformanceKind::Direct)) => protocols.push(protocol),
                Some((_, ConformanceKind::Adapter)) | None => {
                    let marker =
                        StdTrait::parse(&std_path(tcx, trait_def)).is_some_and(StdTrait::is_marker);
                    others |= !marker;
                }
            }
        }
        (protocols, others)
    }

    /// Reports at `span` an opaque type the binding or requirement `def_id` gives that a protocol
    /// of Swift's and a trait of Rust's both bound: Swift knows nothing of it but its protocols.
    pub(in crate::resolve) fn check_platform_opaque(&self, def_id: DefId, span: Span) {
        let tcx = self.tcx;
        let output = tcx
            .instantiate_bound_regions_with_erased(
                tcx.fn_sig(def_id)
                    .instantiate_identity()
                    .skip_normalization(),
            )
            .output();
        let TyKind::Alias(_, alias) = output.kind() else {
            return;
        };
        let opaque = match alias.kind {
            AliasTyKind::Opaque { def_id } => def_id,
            AliasTyKind::Projection { def_id } if tcx.is_impl_trait_in_trait(def_id) => def_id,
            AliasTyKind::Projection { .. }
            | AliasTyKind::Inherent { .. }
            | AliasTyKind::Free { .. } => return,
        };
        let (protocols, others) = self.opaque_bounds(opaque);
        if !protocols.is_empty() && others {
            self.error(
                span,
                "rydshift: an opaque type bounded by a protocol of Swift's is bounded by such protocols and markers alone: Swift knows nothing else of it",
            );
        }
    }

    /// The protocols of Swift's that bound `ty`, where it is an opaque type bounded by those: what
    /// a binding gives as `impl View`, or what a requirement declares it gives, which crosses as
    /// Swift's own value and which Swift names `some View`.
    pub(in crate::resolve) fn platform_alias(&self, ty: Ty<'tcx>) -> Option<Vec<SwiftPath>> {
        let TyKind::Alias(_, alias) = ty.kind() else {
            return None;
        };
        let opaque = match alias.kind {
            AliasTyKind::Opaque { def_id } => def_id,
            AliasTyKind::Projection { def_id } if self.tcx.is_impl_trait_in_trait(def_id) => def_id,
            AliasTyKind::Projection { .. }
            | AliasTyKind::Inherent { .. }
            | AliasTyKind::Free { .. } => return None,
        };
        self.platform_opaque(opaque)
    }
}
