//! What tracks its caller: a `#[track_caller]` function, and a trait's method that it or an impl
//! of it does.

use rustc_hir::def_id::DefId;
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rydshift_ir::item::{CallerKind, RequirementCaller};
use rydshift_ir::types::CallerTracking;

use super::Resolver;

impl Resolver<'_> {
    /// Whether `def_id` is `#[track_caller]`, by its own attribute or its trait method's.
    pub(in crate::resolve) fn tracks(&self, def_id: DefId) -> bool {
        self.tcx
            .body_codegen_attrs(def_id)
            .flags
            .contains(CodegenFnAttrFlags::TRACK_CALLER)
    }

    /// Whether the function `def_id` receives its caller's location, and where Rust's shim
    /// reports it when it calls it with none.
    pub(in crate::resolve) fn caller_kind(&self, def_id: DefId) -> CallerKind {
        if self.tracks(def_id) {
            CallerKind::Tracked {
                definition: self.caller_location(self.tcx.def_span(def_id)),
            }
        } else {
            CallerKind::Own
        }
    }

    /// Whether a call of the closure, or a resumption of the async body, `def_id` hands it the
    /// caller's location.
    pub(in crate::resolve) fn caller_tracking(&self, def_id: DefId) -> CallerTracking {
        if self.tracks(def_id) {
            CallerTracking::Tracked
        } else {
            CallerTracking::Own
        }
    }

    /// Whether a call of the trait method `method` hands the caller's location. Only the impls
    /// in the trait's own crate are counted, so every crate that sees the trait agrees on it. A
    /// trait of the standard library's hands what the runtime's protocols say
    /// (`calls/caller.rs`'s `trait_call_may_track`), whatever its impls in the library do.
    pub(in crate::resolve) fn requirement_caller(&self, method: DefId) -> RequirementCaller {
        let tcx = self.tcx;
        let Some(trait_id) = tcx.trait_of_assoc(method) else {
            return RequirementCaller::Own;
        };
        if !self.is_user(trait_id) {
            return RequirementCaller::Own;
        }
        if self.tracks(method) {
            return RequirementCaller::Tracked;
        }
        let impl_tracks = tcx
            .all_impls(trait_id)
            .filter(|impl_id| impl_id.krate == trait_id.krate)
            .any(|impl_id| {
                tcx.impl_item_implementor_ids(impl_id)
                    .get(&method)
                    .is_some_and(|implementor| self.tracks(*implementor))
            });
        if impl_tracks {
            RequirementCaller::ImplTracked
        } else {
            RequirementCaller::Own
        }
    }

    /// For the method `def_id` of a trait's impl, whether a call of the trait's method hands
    /// the caller's location.
    pub(in crate::resolve) fn impl_requirement(&self, def_id: DefId) -> Option<RequirementCaller> {
        self.tcx.impl_of_assoc(def_id)?;
        let declared = self.tcx.associated_item(def_id).trait_item_def_id()?;
        Some(self.requirement_caller(declared))
    }
}
