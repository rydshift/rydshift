//! The methods of linked impls that only an island runs, as generic code reaches them: through
//! a bound that requires the impl's trait of its type, or a trait object made of the trait.

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_middle::ty::TraitRef;
use rydshift_ir::symbol::SymbolId;

use super::bounds::may_answer;
use crate::resolve::Resolver;

/// For each bound asked of it, the first method of a linked impl that may answer it that only an
/// island runs.
pub(super) struct Through<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    found: FxHashMap<TraitRef<'tcx>, Option<SymbolId>>,
}

impl<'r, 'tcx> Through<'r, 'tcx> {
    pub(super) fn new(resolver: &'r Resolver<'tcx>) -> Self {
        Through {
            resolver,
            found: FxHashMap::default(),
        }
    }

    /// The first method of a linked impl that may answer `bound` that only an island runs.
    pub(super) fn island_only(&mut self, bound: TraitRef<'tcx>) -> Option<SymbolId> {
        if !self.resolver.links_island_only() {
            return None;
        }
        let resolver = self.resolver;
        *self.found.entry(bound).or_insert_with(|| {
            let tcx = resolver.tcx;
            tcx.all_impls(bound.def_id)
                .filter(|implementation| !implementation.is_local())
                .filter(|implementation| may_answer(tcx, *implementation, bound))
                .flat_map(|implementation| tcx.associated_item_def_ids(implementation))
                .filter(|item| tcx.def_kind(**item) == DefKind::AssocFn)
                .filter_map(|item| resolver.symbol_of(*item))
                .find(|symbol| resolver.is_linked_island_only(*symbol))
        })
    }
}
