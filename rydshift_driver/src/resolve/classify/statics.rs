//! What a static holds that island code and translated code must not each keep a copy of.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{TyKind, TypingEnv};

use super::super::thread_local::ThreadLocalPart;
use super::Found;

impl Found<'_, '_> {
    /// Whether `def` is the key of a `thread_local!` whose value has a destructor.
    pub(super) fn drops_thread_local(&self, def: LocalDefId) -> bool {
        let tcx = self.resolver.tcx;
        if !matches!(
            self.resolver.thread_local_part(def),
            Some(ThreadLocalPart::Key { .. })
        ) {
            return false;
        }
        let key = tcx.type_of(def).instantiate_identity().skip_normalization();
        let TyKind::Adt(_, arguments) = key.kind() else {
            return false;
        };
        arguments
            .types()
            .next()
            .is_some_and(|value| value.needs_drop(tcx, TypingEnv::post_analysis(tcx, def)))
    }

    /// Whether `def` is a static that holds state: one that is `mut`, one of each thread, the
    /// key of a `thread_local!`, or one whose value can change behind a shared reference.
    pub(super) fn holds_state(&self, def: LocalDefId) -> bool {
        let tcx = self.resolver.tcx;
        if matches!(
            self.resolver.thread_local_part(def),
            Some(ThreadLocalPart::Key { .. })
        ) {
            return true;
        }
        let DefKind::Static { mutability, .. } = tcx.def_kind(def) else {
            return false;
        };
        let ty = tcx.type_of(def).instantiate_identity().skip_normalization();
        mutability.is_mut()
            || tcx.is_thread_local_static(def.to_def_id())
            || !ty.is_freeze(tcx, TypingEnv::fully_monomorphized())
    }
}
