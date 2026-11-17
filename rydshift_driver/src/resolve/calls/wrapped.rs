//! `Wrapping` and `Saturating`, which a back end holds as the integer each holds: a constant of
//! one (`Saturating::MAX`) is its integer, evaluated, made the wrapper as `Saturating(value)`
//! makes it.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::item::StdItem;

use super::super::body::BodyResolver;
use super::super::paths::std_path;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The constructor of `ty`, where it is a `Wrapping` or a `Saturating` of an integer, and the
    /// integer it holds.
    fn wrapped_integer(&self, ty: Ty<'tcx>) -> Option<(CollectionFunction, Ty<'tcx>)> {
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        let std_type = StdType::parse(&std_path(self.resolver.tcx, adt.did()))?;
        let made = if std_type == StdType::Wrapping {
            CollectionFunction::WrappingNew
        } else if std_type == StdType::Saturating {
            CollectionFunction::SaturatingNew
        } else {
            return None;
        };
        Some((
            made,
            arguments.types().next().filter(|held| held.is_integral())?,
        ))
    }

    /// The constant `def_id` at `args`, of `ty`, where it is a `Wrapping` or a `Saturating`: the
    /// wrapper made of its integer, evaluated.
    pub(in crate::resolve) fn wrapped_constant(
        &self,
        def_id: DefId,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<ExpressionKind> {
        let (made, held) = self.wrapped_integer(ty)?;
        let literal = self.evaluated_scalar(def_id, args, held, span)?;
        let value = Expression {
            kind: ExpressionKind::Literal(literal),
            ty: self.ty(held, span),
            span: self.resolver.span(span),
        };
        Some(ExpressionKind::Call {
            call: Call {
                item: CallItem::Std(StdItem::Collection(made)),
                type_arguments: Vec::new(),
                selected_self_ty: None,
                const_arguments: Vec::new(),
                proofs: Vec::new(),
                layouts: None,
                caller: None,
                site: None,
                provided: None,
            },
            arguments: vec![value],
        })
    }
}
