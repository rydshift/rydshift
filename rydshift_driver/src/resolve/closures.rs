//! Closure bodies and their capture bindings.

use rustc_hir::def_id::DefId;
use rustc_middle::hir::place::{Place, ProjectionKind};
use rustc_middle::thir::{ClosureExpr, ExprId, ExprKind, LocalVarId};
use rustc_middle::ty::{BorrowKind, Ty, UpvarArgs, UpvarCapture};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::{Capture, ClosureKind, Expression, ExpressionKind};
use rydshift_ir::item::Param;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::{CallerTracking, Captures, Cloning, Ty as IrTy, Type, Tys};

use super::body::{BodyResolver, CaptureStep, CapturedPlace};
use super::expr::aggregate::FieldFailure;

/// What of a local a closure's capture may reach: a part it takes by value only through the
/// boxes that own it, one it borrows through references too.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reach {
    OwnedParts,
    ThroughReferences,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The body of the inline constant `constant`, resolved in place as a closure's is: it
    /// has the generics and the locals of the body it is written in.
    pub fn inline_constant(&mut self, id: ExprId, constant: DefId) -> Expression {
        let Some(local) = constant.as_local() else {
            return self.unresolved(id, "an inline constant of another crate");
        };
        let Ok((thir, root)) = self.resolver.tcx.thir_body(local) else {
            return self.unresolved(id, "an inline constant's body");
        };
        let thir = thir.borrow();
        let _owner = self.resolver.enter(constant);
        let mut inner = BodyResolver::new(self.resolver, &thir, constant);
        inner.tracked = self.tracked;
        inner.objects = std::mem::take(&mut self.objects);
        inner.erased = std::mem::take(&mut self.erased);
        inner.locals.clone_from(&self.locals);
        inner.temporary_scopes.clone_from(&self.temporary_scopes);
        let value = inner.expr(root);
        self.absorb(inner);
        value
    }

    /// Takes what the resolver of a body written in this one, a closure's or an inline
    /// constant's, recorded: the locals it declared, and what the back ends find by span in the
    /// body they generate both as one.
    fn absorb(&mut self, mut inner: BodyResolver<'_, 'tcx>) {
        self.objects = inner.object_proofs();
        self.erased = inner.erased_proofs();
        self.locals = inner.locals;
        self.temporary_scopes = inner.temporary_scopes;
        self.placed_borrows.append(&mut inner.placed_borrows);
        self.handed_borrows.append(&mut inner.handed_borrows);
        self.bound_parts.append(&mut inner.bound_parts);
        self.framings.append(&mut inner.framings);
        self.promoted_borrows.append(&mut inner.promoted_borrows);
        self.borrowed_arrays.append(&mut inner.borrowed_arrays);
        self.element_layouts.append(&mut inner.element_layouts);
        self.handed_layouts.append(&mut inner.handed_layouts);
        self.generic_operands.append(&mut inner.generic_operands);
        self.operand_rows.append(&mut inner.operand_rows);
        self.param_referents.append(&mut inner.param_referents);
        self.value_referents.append(&mut inner.value_referents);
    }

    pub fn closure(&mut self, id: ExprId, closure: &ClosureExpr<'tcx>) -> Expression {
        let span = self.thir[id].span;
        let Ok((thir, root)) = self.resolver.tcx.thir_body(closure.closure_id) else {
            return self.unresolved(id, "a closure body");
        };
        let thir = thir.borrow();
        let _owner = self.resolver.enter(closure.closure_id.to_def_id());
        let mut inner = BodyResolver::new(self.resolver, &thir, closure.closure_id.to_def_id());
        inner.captured_places.clone_from(&self.captured_places);
        inner.objects = std::mem::take(&mut self.objects);
        inner.erased = std::mem::take(&mut self.erased);
        let mut captures: Vec<Capture> = Vec::new();
        let mut lent: Vec<Capture> = Vec::new();
        let mut borrowed: Vec<LocalId> = Vec::new();
        // The type of each value taken, beside it.
        let mut taken_types = Vec::new();
        let closure_span = self.resolver.span(span);
        self.resolver
            .record_closure_span(closure.closure_id, closure_span);
        for capture in self.resolver.tcx.closure_captures(closure.closure_id) {
            let variable = LocalVarId(capture.get_root_variable());
            if let Some(local) = self.local(variable) {
                // A closure that borrows a local leaves it where it is; one that takes it
                // owns a value of its own from here on, made where the closure is.
                match capture.info.capture_kind {
                    // The whole local goes to the closure.
                    UpvarCapture::ByValue | UpvarCapture::ByUse
                        if capture.place.projections.is_empty() =>
                    {
                        self.record_capture(local, closure_span);
                        if !captures.iter().any(|taken| taken.local == local) {
                            let value = Expression {
                                kind: ExpressionKind::Local(local),
                                ty: self.ty(capture.place.ty(), span),
                                span: closure_span,
                            };
                            captures.push(Capture {
                                local,
                                value: self.captured_value(value, capture.place.ty(), span),
                            });
                            taken_types.push(capture.place.ty());
                        }
                    }
                    // A part of it does, and the rest stays with the local.
                    UpvarCapture::ByValue | UpvarCapture::ByUse => {
                        if let Some((place, value)) = self.captured_part(
                            variable,
                            local,
                            &capture.place,
                            Reach::OwnedParts,
                            span,
                        ) {
                            let name = self.locals.get(local.0).map_or_else(
                                || String::from("captured"),
                                |declared| declared.name.clone(),
                            );
                            let ty = self.ty(capture.place.ty(), span);
                            let mutable = capture.mutability.is_mut();
                            let taken = self.declare(None, &name, ty, mutable, span);
                            inner.captured_places.push(CapturedPlace {
                                root: variable,
                                steps: place,
                                local: taken,
                            });
                            captures.push(Capture {
                                local: taken,
                                value: self.captured_value(value, capture.place.ty(), span),
                            });
                            taken_types.push(capture.place.ty());
                        }
                    }
                    // A whole local it borrows shared is read where it is.
                    UpvarCapture::ByRef(BorrowKind::Immutable)
                        if capture.place.projections.is_empty() =>
                    {
                        if !borrowed.contains(&local) {
                            borrowed.push(local);
                        }
                    }
                    // A part of one is read through a local of its own, which what the closure
                    // holds of it is.
                    UpvarCapture::ByRef(BorrowKind::Immutable) => {
                        if let Some((place, value)) = self.captured_part(
                            variable,
                            local,
                            &capture.place,
                            Reach::ThroughReferences,
                            span,
                        ) {
                            let name = self.locals.get(local.0).map_or_else(
                                || String::from("lent"),
                                |declared| declared.name.clone(),
                            );
                            let ty = self.ty(capture.place.ty(), span);
                            let read = self.declare(None, &name, ty, false, span);
                            inner.captured_places.push(CapturedPlace {
                                root: variable,
                                steps: place,
                                local: read,
                            });
                            lent.push(Capture { local: read, value });
                        }
                    }
                    UpvarCapture::ByRef(BorrowKind::Mutable | BorrowKind::UniqueImmutable) => {}
                }
                inner.local_ids.insert(variable, local);
            }
        }
        inner.locals.clone_from(&self.locals);
        inner.temporary_scopes.clone_from(&self.temporary_scopes);
        let ty = self.ty(self.thir[id].ty, span);
        let clone = self.closure_clone(&ty, &taken_types, span);
        let params = inner.params(true);
        let body = inner.expr(root);
        inner.record_param_referents(&params, &body);
        self.absorb(inner);
        Expression {
            kind: ExpressionKind::Closure {
                kind: match closure.args {
                    UpvarArgs::Closure(_) => ClosureKind::Function,
                    UpvarArgs::Coroutine(_) => ClosureKind::Coroutine {
                        caller: self
                            .resolver
                            .caller_tracking(closure.closure_id.to_def_id()),
                    },
                    UpvarArgs::CoroutineClosure(_) => ClosureKind::AsyncFunction,
                },
                params,
                body: Box::new(body),
                captures,
                lent,
                borrowed,
                clone,
            },
            ty,
            span: closure_span,
        }
    }

    /// The proofs of `Clone` a clone of a closure of type `ty` copies what it took with: none
    /// where a clone of it is the closure itself.
    fn closure_clone(&self, ty: &Type, taken: &[Ty<'tcx>], span: Span) -> Option<Vec<Proof>> {
        let Type::Function {
            cloning: Cloning::Remakes,
            ..
        } = ty
        else {
            return None;
        };
        Some(
            taken
                .iter()
                .map(|taken| self.prove(StdTrait::Clone, *taken, &[], span))
                .collect(),
        )
    }

    /// The local a closure this body is in took `id`, a part of an enclosing local, into.
    pub(super) fn captured_place(&self, id: ExprId) -> Option<LocalId> {
        let mut steps = Vec::new();
        let mut current = id;
        let root = loop {
            match &self.thir[current].kind {
                ExprKind::Field { lhs, name, .. } => {
                    steps.push(CaptureStep::Field(name.as_usize()));
                    current = *lhs;
                }
                ExprKind::Deref { arg } => {
                    steps.push(CaptureStep::Deref);
                    current = *arg;
                }
                ExprKind::Scope { value, .. } => current = *value,
                ExprKind::UpvarRef { var_hir_id, .. } => break *var_hir_id,
                _ => return None,
            }
        };
        steps.reverse();
        // The innermost closure that took the part reads its own.
        self.captured_places
            .iter()
            .rev()
            .find(|place| place.root == root && place.steps == steps)
            .map(|place| place.local)
    }

    /// The steps to `place`, a part of `local` a closure takes by value, and the expression
    /// that reads it where the closure is made. None, reported, for a part behind a reference,
    /// which nothing can take by value.
    fn captured_part(
        &mut self,
        variable: LocalVarId,
        local: LocalId,
        place: &Place<'tcx>,
        reach: Reach,
        span: Span,
    ) -> Option<(Vec<CaptureStep>, Expression)> {
        let mut steps = Vec::new();
        let mut variants = Vec::new();
        for (index, projection) in place.projections.iter().enumerate() {
            match projection.kind {
                ProjectionKind::Field(field, variant) => {
                    steps.push(CaptureStep::Field(field.as_usize()));
                    variants.push(variant.as_usize());
                }
                ProjectionKind::Deref
                    if place.ty_before_projection(index).is_box()
                        || (reach == Reach::ThroughReferences
                            && place.ty_before_projection(index).is_ref()) =>
                {
                    steps.push(CaptureStep::Deref);
                    variants.push(0);
                }
                ProjectionKind::Deref
                | ProjectionKind::Index
                | ProjectionKind::Subslice
                | ProjectionKind::OpaqueCast
                | ProjectionKind::UnwrapUnsafeBinder => {
                    self.resolver.error(
                        span,
                        "rydshift: a closure takes by value a part of a local that is not a field of it or of a box it holds",
                    );
                    return None;
                }
            }
        }
        // A part an enclosing closure already took is read from that closure's local.
        let taken = self
            .captured_places
            .iter()
            .filter(|taken| taken.root == variable && steps.starts_with(&taken.steps))
            .max_by_key(|taken| taken.steps.len());
        let (base, skipped) = taken.map_or((local, 0), |taken| (taken.local, taken.steps.len()));
        let mut ty = if skipped < place.projections.len() {
            place.ty_before_projection(skipped)
        } else {
            place.ty()
        };
        let mut value = Expression {
            kind: ExpressionKind::Local(base),
            ty: self.ty(ty, span),
            span: self.resolver.span(span),
        };
        for (index, projection) in place.projections.iter().enumerate().skip(skipped) {
            let (Some(step), Some(variant)) = (steps.get(index), variants.get(index)) else {
                return None;
            };
            let kind = match step {
                CaptureStep::Deref => ExpressionKind::Deref(Box::new(value)),
                CaptureStep::Field(field) => {
                    match self.field_access(ty, value, *variant, *field, span) {
                        Ok(kind) => kind,
                        Err(FieldFailure::Unsupported(what)) => {
                            // A capture projects only into a tuple or an ADT, and every
                            // field of the standard library's a program can name is a
                            // `StdField`.
                            self.resolver
                                .error(span, format!("rydshift: {what} is not supported"));
                            return None;
                        }
                        Err(FieldFailure::Reported) => return None,
                    }
                }
            };
            ty = projection.ty;
            value = Expression {
                kind,
                ty: self.ty(ty, span),
                span: self.resolver.span(span),
            };
        }
        Some((steps, value))
    }

    /// A closure that gives a copy of the value of `ty`, a `Copy` type, it takes.
    pub(in crate::resolve) fn copying_closure(&mut self, ty: Ty<'tcx>, span: Span) -> Expression {
        let held = self.ty(ty, span);
        let at = self.resolver.span(span);
        let local = self.declare(None, "value", held.clone(), false, span);
        let value = Expression {
            kind: ExpressionKind::Local(local),
            ty: held.clone(),
            span: at,
        };
        let copied = self.captured_value(value, ty, span);
        Expression {
            kind: ExpressionKind::Closure {
                kind: ClosureKind::StandardFunction,
                params: vec![Param {
                    local,
                    ty: held.clone(),
                    span: at,
                    pattern: None,
                }],
                body: Box::new(copied),
                captures: Vec::new(),
                lent: Vec::new(),
                borrowed: Vec::new(),
                clone: None,
            },
            ty: Type::Function {
                params: Tys::new(vec![held.clone()]),
                output: IrTy::new(held),
                captures: Captures::None,
                cloning: Cloning::Shares,
                caller: CallerTracking::Own,
            },
            span: at,
        }
    }

    /// `value`, of type `ty`, as a closure takes it: copied when it is `Copy`.
    fn captured_value(&self, value: Expression, ty: Ty<'tcx>, span: Span) -> Expression {
        if !self.type_is_copy(ty) {
            return value;
        }
        Expression {
            ty: value.ty.clone(),
            span: value.span,
            kind: ExpressionKind::Copy {
                operand: Box::new(value),
                bound_parts: self.copy_bound_parts(ty, span),
            },
        }
    }
}
