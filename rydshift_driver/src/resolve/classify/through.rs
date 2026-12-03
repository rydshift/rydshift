//! The methods of linked impls that only an island runs, as generic code reaches them: through
//! a bound that requires the impl's trait of its type.

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rydshift_ir::symbol::SymbolId;

use crate::resolve::Resolver;

/// For each trait and struct or enum asked of it, the first method of a linked impl of the
/// trait for the type that only an island runs.
pub(super) struct Through<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    found: FxHashMap<(DefId, DefId), Option<SymbolId>>,
}

impl<'r, 'tcx> Through<'r, 'tcx> {
    pub(super) fn new(resolver: &'r Resolver<'tcx>) -> Self {
        Through {
            resolver,
            found: FxHashMap::default(),
        }
    }

    /// The first method of a linked impl of `bound` for `adt` that only an island runs.
    pub(super) fn island_only(&mut self, bound: DefId, adt: DefId) -> Option<SymbolId> {
        if !self.resolver.links_island_only() {
            return None;
        }
        let resolver = self.resolver;
        *self.found.entry((bound, adt)).or_insert_with(|| {
            let tcx = resolver.tcx;
            tcx.all_impls(bound)
                .filter(|implementation| !implementation.is_local())
                .filter(|implementation| {
                    tcx.type_of(*implementation)
                        .instantiate_identity()
                        .skip_normalization()
                        .ty_adt_def()
                        .is_some_and(|implemented| implemented.did() == adt)
                })
                .flat_map(|implementation| tcx.associated_item_def_ids(implementation))
                .filter(|item| tcx.def_kind(**item) == DefKind::AssocFn)
                .filter_map(|item| resolver.symbol_of(*item))
                .find(|symbol| resolver.is_linked_island_only(*symbol))
        })
    }
}
