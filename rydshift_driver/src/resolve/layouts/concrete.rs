//! The layout of a type an item knows, as rustc lays it out.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{Ty, TypingEnv};
use rustc_span::Span;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::layout::TypeLayout;

use super::{composed, discriminant};
use crate::resolve::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// The layout of `ty`, a type `owner` knows, laid out in `typing_env`.
    pub(in crate::resolve) fn type_layout(
        &self,
        owner: DefId,
        typing_env: TypingEnv<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<TypeLayout> {
        let tcx = self.tcx;
        let erased = tcx.erase_and_anonymize_regions(ty);
        let key = (typing_env, erased);
        if let Some(cached) = self.caches.type_layouts.borrow().get(&key) {
            return Some(cached.clone());
        }
        let reported_before = self.reported.get();
        let Ok(layout) = tcx.layout_of(typing_env.as_query_input(erased)) else {
            self.error_in(
                owner,
                span,
                format!("rydshift: no layout of `{ty}` to hand on"),
            );
            return None;
        };
        let built = TypeLayout {
            memory: composed::memory_layout(tcx, &layout),
            copy: tcx.type_is_copy_modulo_regions(typing_env, erased),
            freeze: erased.is_freeze(tcx, typing_env),
            drop_free: !erased.needs_drop(tcx, typing_env),
            name: rustc_const_eval::util::type_name(tcx, erased),
            identity: TypeIdentity(tcx.type_id_hash(erased).as_u128()),
            discriminant: discriminant::layout(self, erased, span),
        };
        if self.reported.get() == reported_before {
            self.caches
                .type_layouts
                .borrow_mut()
                .insert(key, built.clone());
        }
        Some(built)
    }
}
