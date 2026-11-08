//! What a standard impl specializes on. Proofs carry whether `Eq` or
//! `TrustedRandomAccessNoCoerce` holds so generic code makes the same choice as concrete code.

use rustc_middle::ty::{TraitRef as RustTraitRef, TypeVisitableExt};
use rydshift_ir::call::{EqCapability, TraitId, TrustedCapability};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;

use super::super::super::selection::{core_trait_at, select_impl, std_trait_def};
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
        if select_impl(tcx, self.typing_env, bound).is_some() {
            return EqCapability::Yes;
        }
        if selected.self_ty().has_param() || selected.self_ty().has_aliases() {
            return EqCapability::Handed;
        }
        EqCapability::No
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
        if select_impl(tcx, self.typing_env, bound).is_some() {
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
