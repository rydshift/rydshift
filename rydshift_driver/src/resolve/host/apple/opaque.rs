//! An opaque type bounded by protocols of Swift's: a type only the platform knows, which Swift
//! names `some View` and Rust never sees into.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{AliasTyKind, Ty, TyKind};
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::host::swift::{SwiftHostType, SwiftPath};
use rydshift_ir::std_item::StdTrait;

use crate::resolve::Resolver;
use crate::resolve::paths::std_path;
use crate::resolve::selection::reveal_opaque;

impl<'tcx> Resolver<'tcx> {
    /// The protocols of Swift's that bound the opaque type `opaque`, where it is bounded by those
    /// alone and the markers: a type only the platform knows, which Swift writes `some P` and Rust
    /// never sees into. Rust-only bounds are checked by Rust and need not be written in Swift.
    pub(in crate::resolve) fn platform_opaque(&self, opaque: DefId) -> Option<Vec<SwiftPath>> {
        let (protocols, _) = self.opaque_bounds(opaque);
        (!protocols.is_empty()).then_some(protocols)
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

    /// The trait that stands for a protocol a type conforms to itself and bounds `ty`, where it is
    /// an opaque type one bounds.
    pub(in crate::resolve) fn conforming_bound(&self, ty: Ty<'tcx>) -> Option<DefId> {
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
        self.tcx
            .explicit_item_bounds(opaque)
            .skip_binder()
            .iter()
            .filter_map(|(clause, _)| clause.as_trait_clause())
            .map(|clause| clause.skip_binder().def_id())
            .find(|trait_def| self.conforms_itself(*trait_def))
    }

    /// The type Rust made of what `ty`, an opaque type of the platform's protocols, hides: `None`
    /// where that is only the platform's to know, or is another item's to choose.
    pub(in crate::resolve) fn made_behind(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let made = self.revealed_type(ty);
        let hidden = match made.kind() {
            TyKind::Alias(..) => true,
            _ => matches!(self.apple_type_of(made), Some(SwiftHostType::Opaque { .. })),
        };
        (!hidden).then_some(made)
    }

    /// `ty`, with each `impl Trait` it names as the type it hides: of what a method of a trait
    /// gives, the impl's.
    pub(in crate::resolve) fn revealed_type(&self, ty: Ty<'tcx>) -> Ty<'tcx> {
        self.normalized(reveal_opaque(self.tcx, self.normalized(ty)))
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
