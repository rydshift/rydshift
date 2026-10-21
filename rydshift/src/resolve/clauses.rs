//! The clauses an item declares, with each bound by a trait alias replaced by the clauses the
//! alias stands for, as rustc expands it when it proves one: an alias has no record of its
//! own, so a bound by one is handed the records of what it names.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Clause, GenericArgsRef, Unnormalized};
use rustc_span::Span;

use super::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// The clauses `def_id` declares itself, and not those of the item it is in, at `args`.
    pub(super) fn own_clauses(
        &self,
        def_id: DefId,
        args: GenericArgsRef<'tcx>,
    ) -> Vec<(Clause<'tcx>, Span)> {
        let mut expanded = Vec::new();
        for (clause, span) in self.tcx.clauses_of(def_id).instantiate_own(self.tcx, args) {
            self.expand_aliases(clause.skip_normalization(), span, &mut expanded);
        }
        expanded
    }

    /// The clauses of `def_id` and of the items it is in, at `args`.
    pub(super) fn clauses(&self, def_id: DefId, args: GenericArgsRef<'tcx>) -> Vec<Clause<'tcx>> {
        let span = self.tcx.def_span(def_id);
        let mut expanded = Vec::new();
        for clause in self
            .tcx
            .clauses_of(def_id)
            .instantiate(self.tcx, args)
            .clauses
        {
            self.expand_aliases(clause.skip_normalization(), span, &mut expanded);
        }
        expanded.into_iter().map(|(clause, _span)| clause).collect()
    }

    /// Pushes `clause`, or the clauses of the trait alias it is a bound by, in place: the
    /// order of the clauses is the order of the records an item is handed.
    fn expand_aliases(
        &self,
        clause: Clause<'tcx>,
        span: Span,
        expanded: &mut Vec<(Clause<'tcx>, Span)>,
    ) {
        let tcx = self.tcx;
        let ty::ClauseKind::Trait(predicate) = clause.kind().skip_binder() else {
            expanded.push((clause, span));
            return;
        };
        if !tcx.is_trait_alias(predicate.def_id()) {
            expanded.push((clause, span));
            return;
        }
        let alias = clause.kind().rebind(predicate.trait_ref);
        for (named, _named_span) in tcx
            .explicit_super_clauses_of(predicate.def_id())
            .iter_identity_copied()
            .map(Unnormalized::skip_norm_wip)
        {
            self.expand_aliases(named.instantiate_supertrait(tcx, alias), span, expanded);
        }
    }
}
