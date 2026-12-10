//! What tracks its caller: a `#[track_caller]` function, and a trait's method that it or an impl
//! of it does.

use rustc_hir::def_id::DefId;
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::ty::{GenericArgsRef, Instance, TypingEnv};
use rydshift_ir::item::{CallerKind, RequirementCaller};
use rydshift_ir::located::bound_hands_location;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::CallerTracking;

use super::Resolver;
use super::selection::revealed;

impl<'tcx> Resolver<'tcx> {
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

    /// Whether a call of `def_id` at `generic_args` hands it the caller's location: what the
    /// function Rust resolves it to takes, and through a bound, what any impl of the trait's
    /// crate may take.
    pub(in crate::resolve) fn requires_caller(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        typing_env: TypingEnv<'tcx>,
    ) -> bool {
        let tcx = self.tcx;
        let generic_args = revealed(tcx, tcx.erase_and_anonymize_regions(generic_args));
        match Instance::try_resolve(tcx, typing_env, def_id, generic_args)
            .ok()
            .flatten()
        {
            Some(instance) => instance.def.requires_caller_location(tcx),
            None => match tcx.trait_of_assoc(def_id) {
                Some(trait_id) => {
                    self.requirement_caller(def_id).handed() || self.user_implemented(trait_id)
                }
                None => self.tracks(def_id),
            },
        }
    }

    /// Whether `trait_id` is one of the standard library's whose calls through a bound hand the
    /// program's impl they reach its caller's location, which that impl may track though the
    /// trait's method does not (`rydshift_ir::located::bound_hands_location`).
    fn user_implemented(&self, trait_id: DefId) -> bool {
        !self.is_user(trait_id)
            && StdTrait::parse(&super::paths::std_path(self.tcx, trait_id))
                .is_some_and(bound_hands_location)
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

    /// Whether a call of the trait method `method` hands the caller's location. The impls counted
    /// are those of the trait's own crate, and for a trait of the standard library's those of
    /// every crate of it, so every crate that sees the trait agrees on it.
    pub(in crate::resolve) fn requirement_caller(&self, method: DefId) -> RequirementCaller {
        if let Some(cached) = self
            .caches
            .requirement_callers
            .borrow()
            .get(&method)
            .copied()
        {
            return cached;
        }
        let result = self.requirement_caller_uncached(method);
        self.caches
            .requirement_callers
            .borrow_mut()
            .insert(method, result);
        result
    }

    fn requirement_caller_uncached(&self, method: DefId) -> RequirementCaller {
        let tcx = self.tcx;
        let Some(trait_id) = tcx.trait_of_assoc(method) else {
            return RequirementCaller::Own;
        };
        let standard = !self.is_user(trait_id);
        if self.tracks(method) {
            return RequirementCaller::Tracked;
        }
        // Another crate may implement a public user trait and add `#[track_caller]` to its
        // method. Every crate must therefore make calls through its bounds carry the site.
        let externally_implementable = trait_id
            .as_local()
            .is_none_or(|local| tcx.effective_visibilities(()).is_reachable(local));
        if self.is_user(trait_id) && externally_implementable {
            return RequirementCaller::ImplTracked;
        }
        let impl_tracks = tcx
            .all_impls(trait_id)
            .filter(|impl_id| {
                impl_id.krate == trait_id.krate || (standard && !self.is_user(*impl_id))
            })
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
