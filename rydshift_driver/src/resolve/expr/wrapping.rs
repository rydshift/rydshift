//! A raw pointer to a trait object, a slice or text cast `as` one to a struct that ends in it, as
//! the `Wrapping` coercion it is (`classify/wrapping.rs`).

use rustc_middle::thir::ExprId;
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::coercion::{CoercionKind, WrappingLevel};
use rydshift_ir::expression::ExpressionKind;

use super::super::body::BodyResolver;
use crate::resolve::classify::wrapping::wrapping_levels;
use crate::resolve::layouts::DemandKind;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The cast `as` of `source`, a pointer to a trait object, a slice or text, to `ty`, a pointer
    /// to a struct that ends in it: each struct on the way is made with the value of each of its
    /// other fields, which take no bytes, and what it keeps for its destructor, and a slice's
    /// elements are handed their layout, which the struct's address is read by. Another cast is
    /// none.
    pub(super) fn wrapping_cast(
        &mut self,
        source: ExprId,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<ExpressionKind> {
        let tcx = self.resolver.tcx;
        let from = self.thir[source].ty;
        let (TyKind::RawPtr(pointee, _), TyKind::RawPtr(target, _)) = (from.kind(), ty.kind())
        else {
            return None;
        };
        let inner = tcx.erase_and_anonymize_regions(*pointee);
        let outer = tcx.erase_and_anonymize_regions(*target);
        if inner == outer
            || !matches!(
                inner.kind(),
                TyKind::Dynamic(..) | TyKind::Slice(_) | TyKind::Str
            )
        {
            return None;
        }
        let found = wrapping_levels(self.resolver, self.typing_env, outer, inner)?;
        let mut levels = Vec::with_capacity(found.len());
        for level in found {
            let mut others = Vec::with_capacity(level.others.len());
            for (index, other) in level.others {
                let Some(value) = self.zero(other, span) else {
                    self.resolver.error(
                        span,
                        format!("rydshift: a field of type `{other}`, which takes no bytes, has no value the driver writes; this is a bug in rydshift"),
                    );
                    return None;
                };
                others.push((index, value));
            }
            levels.push(WrappingLevel {
                field: level.field,
                others,
                destructor: self.destructor(level.adt.did(), level.arguments, span),
            });
        }
        let elements = match inner.kind() {
            TyKind::Slice(element) => Some(self.resolver.layout_site(
                self.owner,
                span,
                DemandKind::Standard(vec![*element]),
            )),
            _ => None,
        };
        Some(ExpressionKind::Coerce {
            kind: CoercionKind::Wrapping { levels, elements },
            operand: Box::new(self.expr(source)),
        })
    }
}
