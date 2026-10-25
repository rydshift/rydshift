//! What a standard impl specializes on. `Rc`'s `PartialEq` first asks whether both point to one
//! allocation when what it holds is `Eq`, and its proof then holds the proof that it is.

use rustc_middle::ty::{TraitRef as RustTraitRef, TyKind, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::super::paths::std_path;
use super::super::super::selection::{select_impl, std_trait_def};
use super::ProofCx;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The proof that what an `Rc` holds is `Eq`, for the `PartialEq` of the `Rc` to compare by
    /// identity first. Generic code that cannot tell is an error: the comparison depends on it.
    pub(super) fn identity_proof(&self, selected: RustTraitRef<'tcx>, span: Span) -> Option<Proof> {
        let tcx = self.resolver.tcx;
        if tcx.lang_items().eq_trait() != Some(selected.def_id) {
            return None;
        }
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return None;
        };
        if StdType::parse(&std_path(tcx, adt.did())) != Some(StdType::Rc) {
            return None;
        }
        let held = arguments.types().next()?;
        let eq = std_trait_def(tcx, StdTrait::Eq)?;
        let bound = RustTraitRef::new(tcx, eq, [held]);
        if select_impl(tcx, self.typing_env, bound).is_some() {
            return Some(self.selected_proof(bound, span));
        }
        if held.has_param() || held.has_aliases() {
            self.resolver.error(
                span,
                format!(
                    "rydshift: `==` of an `Rc<{held}>` compares by identity first when `{held}` is `Eq`, which generic code is not told"
                ),
            );
        }
        None
    }
}
