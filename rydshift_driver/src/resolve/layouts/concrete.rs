//! The layout of a type an item knows, as rustc lays it out.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{Ty, TyKind, TypingEnv};
use rustc_span::Span;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::layout::TypeLayout;
use rydshift_ir::layout::measure::{UnsizedMeasure, UnsizedTail};

use super::{composed, discriminant};
use crate::resolve::Resolver;
use crate::resolve::calls::enclosed::{Enclosed, enclosed_in};
use crate::resolve::calls::layouts::BYTE_TEXTS;
use crate::resolve::paths::std_path;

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
            measure: if erased.is_sized(tcx, typing_env) {
                None
            } else {
                self.unsized_measure(owner, typing_env, erased, span)
            },
        };
        if self.reported.get() == reported_before {
            self.caches
                .type_layouts
                .borrow_mut()
                .insert(key, built.clone());
        }
        Some(built)
    }

    /// How generic code measures a value of `ty`, unsized: by its tail, where the type ends in one
    /// inside others, or as the tail itself. `None` where the tail is generic, and generic code
    /// is handed its measure with it.
    fn unsized_measure(
        &self,
        owner: DefId,
        typing_env: TypingEnv<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<UnsizedMeasure> {
        let tcx = self.tcx;
        let enclosed = match enclosed_in(tcx, typing_env, ty) {
            Ok(enclosed) => enclosed,
            Err(what) => {
                self.error_in(owner, span, format!("rydshift: {what} is not supported"));
                return None;
            }
        };
        let tail_ty = enclosed.as_ref().map_or(ty, Enclosed::tail);
        let tail = match tail_ty.kind() {
            TyKind::Dynamic(..) => UnsizedTail::Object,
            TyKind::Str => UnsizedTail::Text,
            TyKind::Slice(element) => {
                let Ok(laid) = tcx.layout_of(typing_env.as_query_input(*element)) else {
                    self.error_in(
                        owner,
                        span,
                        format!("rydshift: no layout of `{element}` to hand on"),
                    );
                    return None;
                };
                UnsizedTail::Slice(composed::memory_layout(tcx, &laid))
            }
            TyKind::Adt(adt, _) if BYTE_TEXTS.contains(&std_path(tcx, adt.did()).as_str()) => {
                UnsizedTail::Bytes
            }
            _ => return None,
        };
        match enclosed {
            Some(enclosed) => enclosed.measure(tail, |def_id| self.symbol_of(def_id)),
            None => Some(UnsizedMeasure {
                steps: Vec::new(),
                prefixes: Vec::new(),
                tail,
            }),
        }
    }
}
