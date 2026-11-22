//! What Rust does by a function pointer's address, which no function of a translated program
//! has: hashing one and ordering one. A proof of either is refused where it is made, and so is a
//! call whose callee's bounds ask either of one, as a collection's method of its keys does: a
//! collection is built with the records of its keys, and hashes and orders by them only there.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, TyKind, Unnormalized};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use crate::resolve::body::BodyResolver;
use crate::resolve::paths::std_path;
use crate::resolve::selection::reveal_opaque;

pub(in crate::resolve) const ADDRESSED: &str = "rydshift: a function pointer hashed or ordered, which Rust does by its address, which no function of the translated program has";

/// Whether `trait_ref` hashes or orders a function pointer.
pub(in crate::resolve) fn addressed(trait_ref: &TraitRef) -> bool {
    matches!(
        trait_ref.trait_id,
        TraitId::Std(StdTrait::Hash | StdTrait::PartialOrd | StdTrait::Ord)
    ) && matches!(trait_ref.self_ty, Type::Function { .. })
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Refuses the call of `def_id` at `generic_args` where a bound of it hashes or orders a
    /// function pointer.
    pub(in crate::resolve) fn refuse_addressed_bounds(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) {
        let tcx = self.resolver.tcx;
        let addressed = self
            .resolver
            .clauses(def_id, generic_args)
            .into_iter()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref)
            .any(|trait_ref| {
                let self_ty = trait_ref.self_ty();
                let self_ty = reveal_opaque(
                    tcx,
                    tcx.try_normalize_erasing_regions(
                        self.typing_env,
                        Unnormalized::new_wip(self_ty),
                    )
                    .unwrap_or(self_ty),
                );
                matches!(self_ty.kind(), TyKind::FnPtr(..))
                    && matches!(
                        StdTrait::parse(&std_path(tcx, trait_ref.def_id)),
                        Some(StdTrait::Hash | StdTrait::PartialOrd | StdTrait::Ord)
                    )
            });
        if addressed {
            self.resolver.error(span, ADDRESSED);
        }
    }
}
