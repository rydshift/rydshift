//! What a standard impl specializes on. `Rc`'s `PartialEq` first asks whether both point to one
//! allocation when what it holds is `Eq`, and its proof then holds the proof that it is; `Zip`'s
//! `Debug` writes `Zip` alone where both its iterators are `TrustedRandomAccessNoCoerce`.

use rustc_middle::ty::{TraitRef as RustTraitRef, TyKind, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::super::paths::std_path;
use super::super::super::selection::{core_trait_at, select_impl, std_trait_def};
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

    /// Whether `Zip`'s `Debug` writes `Zip` alone, as Rust's does where both its iterators are
    /// `TrustedRandomAccessNoCoerce`, whose state it does not read mid-iteration. Generic code that
    /// cannot tell is an error: what is written depends on it.
    pub(super) fn zip_written_alone(&self, selected: RustTraitRef<'tcx>, span: Span) -> bool {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(_, arguments) = selected.self_ty().kind() else {
            return false;
        };
        let Some(trusted) = core_trait_at(tcx, TRUSTED_RANDOM_ACCESS) else {
            self.resolver.error(
                span,
                "rydshift: the standard library has no `TrustedRandomAccessNoCoerce`, which a `Zip`'s `Debug` asks of its iterators",
            );
            return false;
        };
        let mut iterators = arguments.types().take(2);
        let (Some(first), Some(second)) = (iterators.next(), iterators.next()) else {
            return false;
        };
        if [first, second]
            .iter()
            .any(|iterator| iterator.has_param() || iterator.has_aliases())
        {
            self.resolver.error(
                span,
                "rydshift: a `Zip`'s `Debug` writes its iterators unless both are `TrustedRandomAccessNoCoerce`, which generic code is not told",
            );
            return false;
        }
        [first, second].iter().all(|iterator| {
            select_impl(
                tcx,
                self.typing_env,
                RustTraitRef::new(tcx, trusted, [*iterator]),
            )
            .is_some()
        })
    }
}

/// The trait `Zip`'s `Debug` specializes on.
const TRUSTED_RANDOM_ACCESS: &str = "core::iter::adapters::zip::TrustedRandomAccessNoCoerce";
