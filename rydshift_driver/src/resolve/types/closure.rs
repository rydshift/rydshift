//! Closure clone-capability classification, memoized per closure `DefId`.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, TyKind, TypingEnv};
use rustc_span::Span;
use rydshift_ir::types::Cloning;

use crate::resolve::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// How a clone of the closure `definition` is made: from clones of what it holds where it
    /// is `Clone` and holds what a clone must copy, because it is not `Copy` or the closure may
    /// change it; and as the closure itself otherwise.
    pub(super) fn closure_cloning(&self, definition: DefId, span: Span) -> Cloning {
        if let Some(cached) = self
            .caches
            .closure_cloning
            .borrow()
            .get(&definition)
            .copied()
        {
            return cached;
        }
        let reported_before = self.reported.get();
        let tcx = self.tcx;
        let typing_env = TypingEnv::post_analysis(tcx, tcx.typeck_root_def_id(definition));
        let ty = tcx
            .type_of(definition)
            .instantiate_identity()
            .skip_normalization();
        let TyKind::Closure(_, arguments) = ty.kind() else {
            self.error(
                span,
                format!("rydshift: the closure `{ty}` is not a closure where it is made"),
            );
            return Cloning::Shares;
        };
        let closure = arguments.as_closure();
        let cloned = tcx.lang_items().clone_trait().is_some_and(|clone| {
            self.select_impl(typing_env, ty::TraitRef::new(tcx, clone, [ty]))
                .is_some()
        });
        let copied = closure.upvar_tys().iter().all(|held| {
            tcx.type_is_copy_modulo_regions(typing_env, held) && held.is_freeze(tcx, typing_env)
        });
        let unchanged = match definition.as_local() {
            Some(local) => tcx
                .closure_captures(local)
                .iter()
                .all(|capture| !capture.mutability.is_mut()),
            None => closure.kind() == ty::ClosureKind::Fn,
        };
        let cloning = if cloned && !(copied && unchanged) {
            Cloning::Remakes
        } else {
            Cloning::Shares
        };
        if self.reported.get() == reported_before {
            self.caches
                .closure_cloning
                .borrow_mut()
                .insert(definition, cloning);
        }
        cloning
    }
}
