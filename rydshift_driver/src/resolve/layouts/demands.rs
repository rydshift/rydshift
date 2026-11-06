//! What a site of a body demands of the layouts its item is handed, recorded as it is resolved
//! and settled once the crate is (`mod.rs`).

use rustc_hir::def_id::DefId;
use rustc_middle::ty::Ty;
use rustc_span::Span;
use rydshift_ir::layout::LayoutSite;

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
        self.demand(owner, span, kind, true)
    }

    /// Records what a hash map reads of its entries, which nothing has to hand it.
    pub(in crate::resolve) fn growth_layout_site(
        &self,
        owner: DefId,
        span: Span,
        entry: Ty<'tcx>,
    ) -> LayoutSite {
        self.demand(owner, span, DemandKind::Standard(vec![entry]), false)
    }

    /// Records what vectors made in `owner` read of their elements, each of `elements`, which
    /// nothing has to hand it.
    pub(in crate::resolve) fn growth_layouts_site(
        &self,
        owner: DefId,
        span: Span,
        elements: Vec<Ty<'tcx>>,
    ) -> LayoutSite {
        self.demand(owner, span, DemandKind::Standard(elements), false)
    }

    fn demand(&self, owner: DefId, span: Span, kind: DemandKind<'tcx>, hard: bool) -> LayoutSite {
        let mut demands = self.layout_demands.borrow_mut();
        let index = demands.demands.len();
        demands.demands.push(Demand {
            owner: self.tcx.typeck_root_def_id(owner),
            span,
            kind,
            hard,
        });
        LayoutSite {
            krate: local_crate_key(self.tcx),
            index,
        }
    }
}
