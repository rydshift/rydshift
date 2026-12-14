//! How the export writes what names a slot: each slot as its proxy.

use rustc_middle::ty::{TyCtxt, TypeFoldable};

use super::super::printed;
use super::folders::{Inferring, Writing};
use super::{Slots, lifetime_name, proxy_name};

impl<'tcx> Slots<'tcx> {
    /// The proxy of the slot at `place` as the export names its type, with its lifetimes.
    pub(in crate::resolve) fn proxy(&self, place: usize) -> String {
        let lifetimes = self.lifetime_names();
        if lifetimes.is_empty() {
            proxy_name(place)
        } else {
            format!("{}<{}>", proxy_name(place), lifetimes.join(", "))
        }
    }

    /// The proxy of the slot at `place` as the export names it in an expression, rustc
    /// inferring its lifetimes.
    pub(in crate::resolve) fn proxy_inferred(&self, place: usize) -> String {
        if self.lifetimes.is_empty() {
            proxy_name(place)
        } else {
            let elided = vec!["'_"; self.lifetimes.len()];
            format!("{}<{}>", proxy_name(place), elided.join(", "))
        }
    }

    /// The function's lifetimes as every proxy names them.
    pub(in crate::resolve) fn lifetime_names(&self) -> Vec<String> {
        (0..self.lifetimes.len()).map(lifetime_name).collect()
    }

    /// `value` as the export writes it: each slot as its proxy, and each of the function's
    /// lifetimes by the name the proxies give it.
    pub(in crate::resolve) fn writing<T: TypeFoldable<TyCtxt<'tcx>>>(
        &self,
        tcx: TyCtxt<'tcx>,
        value: T,
    ) -> T {
        value.fold_with(&mut Writing { tcx, slots: self })
    }

    /// `value` printed as an expression of the export names it: each slot as its proxy, and
    /// every lifetime left to rustc.
    pub(in crate::resolve) fn inferred<T: TypeFoldable<TyCtxt<'tcx>> + std::fmt::Display>(
        &self,
        tcx: TyCtxt<'tcx>,
        value: T,
    ) -> String {
        printed(
            tcx.erase_and_anonymize_regions(value.fold_with(&mut Inferring { tcx, slots: self })),
        )
    }

    /// `value` printed as the export writes it.
    pub(in crate::resolve) fn written<T: TypeFoldable<TyCtxt<'tcx>> + std::fmt::Display>(
        &self,
        tcx: TyCtxt<'tcx>,
        value: T,
    ) -> String {
        printed(self.writing(tcx, value))
    }
}
