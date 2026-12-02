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
        let Ok(layout) = tcx.layout_of(typing_env.as_query_input(ty)) else {
            self.error_in(
                owner,
                span,
                format!("rydshift: no layout of `{ty}` to hand on"),
            );
            return None;
        };
        Some(TypeLayout {
            memory: composed::memory_layout(tcx, &layout),
            copy: tcx.type_is_copy_modulo_regions(typing_env, ty),
            freeze: ty.is_freeze(tcx, typing_env),
            drop_free: !ty.needs_drop(tcx, typing_env),
            name: rustc_const_eval::util::type_name(tcx, ty),
            identity: TypeIdentity(tcx.type_id_hash(ty).as_u128()),
            discriminant: discriminant::layout(self, ty, span),
        })
    }
}
