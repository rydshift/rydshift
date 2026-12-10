//! What a standard impl specializes on. Proofs carry whether `Eq` or
//! `TrustedRandomAccessNoCoerce` holds so generic code makes the same choice as concrete code.

use rustc_middle::ty::{TraitRef as RustTraitRef, TypeVisitableExt};
use rustc_span::{Span, sym};
use rydshift_ir::call::{EqCapability, Proof, TraitId, TrustedCapability};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;

use super::super::super::selection::{SelectedImpl, core_trait_at, std_trait_def};
use super::ProofCx;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// Whether a `PartialEq` implementation is also `Eq`. Standard implementations such as
    /// `Rc` specialize on this fact, so generic code reads it from the evidence its caller hands.
    pub(super) fn eq_capability(
        &self,
        selected: RustTraitRef<'tcx>,
        trait_id: TraitId,
    ) -> EqCapability {
        let tcx = self.resolver.tcx;
        if trait_id != TraitId::Std(StdTrait::PartialEq) {
            return EqCapability::No;
        }
        let Some(eq) = std_trait_def(tcx, StdTrait::Eq) else {
            return EqCapability::No;
        };
        let bound = RustTraitRef::new(tcx, eq, [selected.self_ty()]);
        if self.resolver.select_impl(self.typing_env, bound).is_some() {
            return EqCapability::Yes;
        }
        if selected.self_ty().has_param() || selected.self_ty().has_aliases() {
            return EqCapability::Handed;
        }
        EqCapability::No
    }

    /// Of a `PartialEq` impl that is also `Eq`, the proof of the program's impl of `Eq` where it
    /// writes its own `assert_receiver_is_total_eq`, which the standard library's never do.
    pub(super) fn asserted_eq(
        &self,
        selected: RustTraitRef<'tcx>,
        eq: EqCapability,
        span: Span,
    ) -> Option<Box<Proof>> {
        let tcx = self.resolver.tcx;
        if eq != EqCapability::Yes || self.asserting.get() {
            return None;
        }
        let eq_trait = std_trait_def(tcx, StdTrait::Eq)?;
        let bound = RustTraitRef::new(tcx, eq_trait, [selected.self_ty()]);
        let Some(SelectedImpl::Impl { impl_id, .. }) =
            self.resolver.select_impl(self.typing_env, bound)
        else {
            return None;
        };
        let writes_own = self.resolver.is_user(impl_id)
            && tcx.associated_item_def_ids(impl_id).iter().any(|item| {
                tcx.associated_item(*item)
                    .trait_item_def_id()
                    .is_some_and(|declared| {
                        tcx.is_diagnostic_item(sym::assert_receiver_is_total_eq, declared)
                    })
            });
        if !writes_own {
            return None;
        }
        self.asserting.set(true);
        let proof = self.selected_proof(bound, span);
        self.asserting.set(false);
        Some(Box::new(proof))
    }

    /// Whether a debugged iterator is `TrustedRandomAccessNoCoerce`. A `Zip` specializes its
    /// output on this fact, so generic evidence carries the caller's answer.
    pub(super) fn trusted_capability(
        &self,
        selected: RustTraitRef<'tcx>,
        trait_id: TraitId,
    ) -> TrustedCapability {
        let tcx = self.resolver.tcx;
        if trait_id != TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) {
            return TrustedCapability::No;
        }
        let Some(trusted) = core_trait_at(tcx, TRUSTED_RANDOM_ACCESS) else {
            return TrustedCapability::No;
        };
        let bound = RustTraitRef::new(tcx, trusted, [selected.self_ty()]);
        if self.resolver.select_impl(self.typing_env, bound).is_some() {
            return TrustedCapability::Yes;
        }
        if selected.self_ty().has_param() || selected.self_ty().has_aliases() {
            return TrustedCapability::Handed;
        }
        TrustedCapability::No
    }
}

/// The trait `Zip`'s `Debug` specializes on.
const TRUSTED_RANDOM_ACCESS: &str = "core::iter::adapters::zip::TrustedRandomAccessNoCoerce";
