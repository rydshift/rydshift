//! What a site of a body demands of the layouts its item is handed, recorded as it is resolved
//! and settled once the crate is (`mod.rs`).

use rustc_hir::def_id::DefId;
use rustc_middle::ty::Ty;
use rustc_span::Span;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::link::NeedKind;

use super::super::{Resolver, local_crate_key};
use super::{Demand, DemandKind};

impl<'tcx> Resolver<'tcx> {
    /// Records what a site written in `owner` demands, and names where what it hands on is kept.
    pub(in crate::resolve) fn layout_site(
        &self,
        owner: DefId,
        span: Span,
        kind: DemandKind<'tcx>,
    ) -> LayoutSite {
        self.demand(owner, span, kind, NeedKind::Hard)
    }

    /// Records what a hash map reads of its entries, which nothing has to hand it.
    pub(in crate::resolve) fn growth_layout_site(
        &self,
        owner: DefId,
        span: Span,
        entry: Ty<'tcx>,
    ) -> LayoutSite {
        self.demand(
            owner,
            span,
            DemandKind::Standard(vec![entry]),
            NeedKind::Soft,
        )
    }

    /// Records what vectors made in `owner` read of their elements, each of `elements`, which
    /// nothing has to hand it.
    pub(in crate::resolve) fn growth_layouts_site(
        &self,
        owner: DefId,
        span: Span,
        elements: Vec<Ty<'tcx>>,
    ) -> LayoutSite {
        self.demand(owner, span, DemandKind::Standard(elements), NeedKind::Soft)
    }

    /// Records the identity of `ty`, a type built of `owner`'s parameters, which its callers hand
    /// it whole.
    pub(in crate::resolve) fn identity_site(
        &self,
        owner: DefId,
        span: Span,
        ty: Ty<'tcx>,
    ) -> LayoutSite {
        self.demand(owner, span, DemandKind::Standard(vec![ty]), NeedKind::Whole)
    }

    /// Records the layouts of `types`, the own type parameters of a method the call at `span`
    /// reaches, which it hands the method whole while it runs (`calls/framings.rs`).
    pub(in crate::resolve) fn framing_site(
        &self,
        owner: DefId,
        span: Span,
        types: Vec<Ty<'tcx>>,
    ) -> LayoutSite {
        self.demand(owner, span, DemandKind::Standard(types), NeedKind::Whole)
    }

    fn demand(
        &self,
        owner: DefId,
        span: Span,
        kind: DemandKind<'tcx>,
        need: NeedKind,
    ) -> LayoutSite {
        let mut demands = self.layout_demands.borrow_mut();
        let index = demands.demands.len();
        let associated = demands.proving;
        demands.demands.push(Demand {
            owner: self.tcx.typeck_root_def_id(owner),
            span,
            kind,
            need,
            associated,
            made_in: self.proof_being_made(),
        });
        LayoutSite {
            krate: local_crate_key(self.tcx),
            index,
        }
    }
}
