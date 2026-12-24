//! Raw pointers, each the reference it was made of or no value: a pointer made of a borrow, and
//! one read as the reference it is.

use rustc_data_structures::fx::FxHashMap;
use rustc_middle::thir::{ExprId, ExprKind, Thir};
use rustc_middle::ty::layout::LayoutError;
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::Call;
use rydshift_ir::coercion::{CoercionKind, NullCheck, NullMade};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::for_loops::strip_scopes;
use super::helpers::dynamic_behind_references;
use crate::resolve::layouts::DemandKind;

/// How the place a dereference of a raw pointer reaches is used, which decides what Rust's
/// checks of undefined behavior refuse of a null pointer: borrowed, borrowed raw, or read,
/// written or moved, each at the span the check reports.
#[derive(Clone, Copy)]
pub(in crate::resolve) enum PointerUse {
    Borrowed(Span),
    RawBorrowed,
    Placed(Span),
}

/// The use of each dereference of a raw pointer in `thir`: that of the place the projections
/// of it end in.
pub(in crate::resolve) fn pointer_uses(thir: &Thir<'_>) -> FxHashMap<ExprId, PointerUse> {
    let mut projected = FxHashMap::default();
    let mut borrowed = FxHashMap::default();
    for (id, expr) in thir.exprs.iter_enumerated() {
        match &expr.kind {
            ExprKind::Field { lhs: inner, .. }
            | ExprKind::Index { lhs: inner, .. }
            | ExprKind::Scope { value: inner, .. }
            | ExprKind::PlaceTypeAscription { source: inner, .. }
            | ExprKind::PlaceUnwrapUnsafeBinder { source: inner } => {
                projected.insert(*inner, id);
            }
            ExprKind::Borrow { arg, .. } => {
                borrowed.insert(*arg, PointerUse::Borrowed(expr.span));
            }
            ExprKind::RawBorrow { arg, .. } => {
                borrowed.insert(*arg, PointerUse::RawBorrowed);
            }
            _ => {}
        }
    }
    thir.exprs
        .iter_enumerated()
        .filter(
            |(_, expr)| matches!(&expr.kind, ExprKind::Deref { arg } if thir[*arg].ty.is_raw_ptr()),
        )
        .map(|(id, _)| {
            let mut place = id;
            while let Some(projection) = projected.get(&place) {
                place = *projection;
            }
            let used = borrowed
                .get(&place)
                .copied()
                .unwrap_or(PointerUse::Placed(thir[place].span));
            (id, used)
        })
        .collect()
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The pointer `pointer` read as the reference it is, as `deref`, `*pointer`, reads it.
    pub(super) fn pointer_reference(&mut self, deref: ExprId, pointer: ExprId) -> Expression {
        let operand = self.place_operand(pointer);
        let (Type::RawPointer { mutable, pointee }, TyKind::RawPtr(rustc_pointee, _)) =
            (&operand.ty, self.thir[pointer].ty.kind())
        else {
            return self.unresolved(pointer, "a raw pointer of no pointer type");
        };
        let check = self.null_check(deref, *rustc_pointee);
        let ty = Type::Reference {
            mutable: *mutable,
            pointee: pointee.clone(),
        };
        let span = operand.span;
        Expression {
            kind: ExpressionKind::Coerce {
                kind: CoercionKind::PointerReference { check },
                operand: Box::new(operand),
            },
            ty,
            span,
        }
    }

    /// What Rust's checks of undefined behavior, where the program is built with them, refuse of
    /// the pointer `deref` reads while it is null: nothing borrowed raw or unsized, and nothing
    /// read of a zero-sized pointee, as `CheckNull` inserts them.
    fn null_check(&self, deref: ExprId, pointee: Ty<'tcx>) -> Option<NullCheck> {
        let tcx = self.resolver.tcx;
        if !tcx.sess.ub_checks() {
            return None;
        }
        let used = self
            .pointer_uses
            .get(&deref)
            .copied()
            .unwrap_or(PointerUse::Placed(self.thir[deref].span));
        let erased = tcx.erase_and_anonymize_regions(pointee);
        if !erased.is_sized(tcx, self.typing_env) {
            return None;
        }
        let (made, span) = match used {
            PointerUse::RawBorrowed => return None,
            PointerUse::Borrowed(span) => (NullMade::Reference, span),
            PointerUse::Placed(span) => {
                match tcx.layout_of(self.typing_env.as_query_input(erased)) {
                    Ok(layout) if layout.is_zst() => return None,
                    Ok(_) => (NullMade::Place, span),
                    Err(LayoutError::TooGeneric(_)) => (
                        NullMade::SizedPlace(self.resolver.layout_site(
                            self.owner,
                            span,
                            DemandKind::Standard(vec![pointee]),
                        )),
                        span,
                    ),
                    Err(_) => {
                        self.resolver.error(
                            span,
                            "rydshift: no layout of what a raw pointer read here points at",
                        );
                        return None;
                    }
                }
            }
        };
        Some(NullCheck {
            made,
            location: self.caller(span),
        })
    }

    /// The place a raw borrow of `place` borrows: through a reference made of a place for it,
    /// as rustc writes `&place as *const T`, that place.
    pub(super) fn raw_place(&self, place: ExprId) -> ExprId {
        let thir = self.thir;
        if let ExprKind::Deref { arg } = &thir[strip_scopes(thir, place)].kind
            && let ExprKind::Borrow { arg: borrowed, .. } = &thir[strip_scopes(thir, *arg)].kind
            && !dynamic_behind_references(thir[place].ty)
        {
            return *borrowed;
        }
        place
    }

    /// The reference a raw borrow of `place` makes its pointer of, as `ExprKind::Borrow` borrows.
    pub(super) fn raw_borrowed(&mut self, place: ExprId, mutable: bool, span: Span) -> Expression {
        let place_ty = self.thir[place].ty;
        let tcx = self.resolver.tcx;
        let region = tcx.lifetimes.re_erased;
        let borrow = if mutable {
            Ty::new_mut_ref(tcx, region, place_ty)
        } else {
            Ty::new_imm_ref(tcx, region, place_ty)
        };
        if dynamic_behind_references(place_ty) {
            return self.object_borrowed(place, mutable, borrow, span);
        }
        self.borrow_of(place, mutable, borrow, span)
    }

    /// The borrow, a `&mut` where `mutable`, of `place`, a trait object or a reference that leads
    /// to one.
    pub(super) fn object_borrowed(
        &mut self,
        place: ExprId,
        mutable: bool,
        borrow: Ty<'tcx>,
        span: Span,
    ) -> Expression {
        let thir = self.thir;
        if let ExprKind::Deref { arg: reference } = &thir[strip_scopes(thir, place)].kind
            && let TyKind::Ref(_, _, mutability) = thir[*reference].ty.kind()
            && mutability.is_mut() == mutable
        {
            return self.expr(*reference);
        }
        if mutable {
            self.borrow_of(place, mutable, borrow, span)
        } else {
            self.expr(place)
        }
    }

    fn borrow_of(
        &mut self,
        place: ExprId,
        mutable: bool,
        borrow: Ty<'tcx>,
        span: Span,
    ) -> Expression {
        let borrowed = Expression {
            kind: ExpressionKind::Borrow {
                mutable,
                place: Box::new(self.place_operand(place)),
            },
            ty: self.ty(borrow, span),
            span: self.resolver.span(span),
        };
        // A `&mut` is placed where it is made, which finds where its part lies by its span, as an
        // ordinary borrow's.
        self.record_borrowed_part(place, borrowed.span, span);
        borrowed
    }

    /// The cast `as` of `source`, a pointer to a slice, to `ty`, a pointer erased to `*const ()`,
    /// as the call of `cast` it is: the erased pointer keeps where the slice's elements lie, which
    /// it is handed the layout of. Another cast is none.
    pub(super) fn erased_slice_cast(
        &mut self,
        source: ExprId,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<ExpressionKind> {
        let from = self.thir[source].ty;
        let (TyKind::RawPtr(pointee, _), TyKind::RawPtr(target, _)) = (from.kind(), ty.kind())
        else {
            return None;
        };
        let TyKind::Slice(element) = pointee.kind() else {
            return None;
        };
        if !target.is_unit() {
            return None;
        }
        let layouts =
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(vec![*element]));
        let call = Call {
            type_arguments: vec![self.ty(*pointee, span), self.ty(*target, span)],
            layouts: Some(layouts),
            ..Call::std(StdItem::Mem(MemFunction::PointerCast))
        };
        Some(ExpressionKind::Call {
            call,
            arguments: vec![self.expr(source)],
        })
    }
}
