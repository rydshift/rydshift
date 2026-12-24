//! Expressions.

pub(in crate::resolve) mod aggregate;
mod coercions;
mod control;
pub(in crate::resolve) mod helpers;
pub(in crate::resolve) mod pointers;
mod std_aggregate;
mod tries;
pub(in crate::resolve) mod within;
mod wrapping;

use rustc_hir::def::DefKind;
use rustc_middle::mir::{BorrowKind, UnOp};
use rustc_middle::thir::{ExprId, ExprKind, LogicalOp as ThirLogicalOp};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{TraitRef as RustTraitRef, TyKind};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::operator::{BinaryOp, LogicalOp, UnaryOp};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::constant::StdConstant;
use rydshift_ir::types::Type;

use super::body::BodyResolver;
use super::classify::scan::static_mut_place;
use super::for_loops::looped_under_scopes;
use super::paths::std_key;
use helpers::{
    binary_op, binary_panics, contains_dynamic, dynamic_behind_references, index_expression,
};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The expression `id`, on a stack grown as it nests: code a macro writes can nest an
    /// expression far deeper than the compiler thread's stack holds, as rustc's own passes allow.
    pub fn expr(&mut self, id: ExprId) -> Expression {
        super::nested(|| self.expr_here(id))
    }

    fn expr_here(&mut self, id: ExprId) -> Expression {
        let thir = self.thir;
        let expr = &thir[id];
        let span = expr.span;
        let copied_place = matches!(
            expr.kind,
            ExprKind::VarRef { .. }
                | ExprKind::UpvarRef { .. }
                | ExprKind::Field { .. }
                | ExprKind::Index { .. }
                | ExprKind::Deref { .. }
        ) && self
            .resolver
            .tcx
            .type_is_copy_modulo_regions(self.typing_env, expr.ty);
        let mark = self.pending_mark();
        let kind = match &expr.kind {
            // Wrappers that say where a value is used, not what it is.
            ExprKind::Scope {
                region_scope,
                value,
                ..
            } if let Some(looped) = looped_under_scopes(thir, *value) => {
                self.loop_expression(Some(*region_scope), looped)
            }
            ExprKind::Scope {
                region_scope,
                value,
                ..
            } => {
                let value = self.expr(*value);
                return self.close_scope(*region_scope, value);
            }
            ExprKind::ValueExpr { source: value }
            | ExprKind::NeverToAny { source: value }
            | ExprKind::ValueTypeAscription { source: value, .. }
            | ExprKind::PlaceTypeAscription { source: value, .. } => return self.expr(*value),
            ExprKind::Literal { lit, neg } => match self.literal(&lit.node, *neg, expr.ty, span) {
                Some(literal) => ExpressionKind::Literal(literal),
                None => return self.unresolved(id, "this literal"),
            },
            ExprKind::NonHirLiteral { lit, .. } => {
                match super::literals::scalar_literal(*lit, expr.ty) {
                    Some(literal) => ExpressionKind::Literal(literal),
                    None => return self.unresolved(id, "this compiler literal"),
                }
            }
            ExprKind::ConstParam { param, .. } => {
                if let Some(given) = self
                    .given
                    .and_then(|given| given.get(usize::try_from(param.index).ok()?))
                    .and_then(|argument| argument.as_const())
                    .and_then(|constant| self.resolver.const_expression(constant, span))
                {
                    return given;
                }
                match self.resolver.param_id(param.index, param.name, span) {
                    Some(param) => ExpressionKind::Literal(Literal::ConstParameter(param)),
                    // Reported as a defect where it was looked up.
                    None => {
                        return Expression {
                            kind: ExpressionKind::Literal(Literal::Unit),
                            ty: Type::Never,
                            span: self.resolver.span(span),
                        };
                    }
                }
            }
            // A generic constant is the function of its generics that gives its value.
            ExprKind::NamedConst { def_id, args, .. }
                if self.resolver.is_user(*def_id)
                    && self.resolver.tcx.def_kind(*def_id) == DefKind::Const
                    && self.resolver.tcx.generics_of(*def_id).count() != 0 =>
            {
                match self.resolver.symbol_of(*def_id) {
                    Some(symbol) => ExpressionKind::Call {
                        call: self.function_call(symbol, *def_id, args, span),
                        arguments: Vec::new(),
                    },
                    None => return self.unresolved(id, "an unresolved constant item"),
                }
            }
            // A constant of the crate's is an item; an anonymous one, such as the discriminant
            // a variant is given, is evaluated, as a constant of another crate is.
            ExprKind::NamedConst { def_id, args, .. }
                if self.resolver.is_user(*def_id)
                    && matches!(
                        self.resolver.tcx.def_kind(*def_id),
                        DefKind::Const | DefKind::AssocConst
                    ) =>
            {
                match self.resolver.symbol_of(*def_id) {
                    Some(symbol) => {
                        let ty = self.ty(expr.ty, span);
                        ExpressionKind::Constant {
                            symbol,
                            read: super::items::constant_read(self.resolver, expr.ty, &ty),
                            proof: self
                                .resolver
                                .tcx
                                .trait_of_assoc(*def_id)
                                .map(|trait_id| {
                                    self.selected_proof(
                                        RustTraitRef::from_assoc(self.resolver.tcx, trait_id, args),
                                        span,
                                    )
                                })
                                .map(Box::new),
                            bound_parts: self.copy_bound_parts(expr.ty, span),
                        }
                    }
                    None => return self.unresolved(id, "an unresolved constant item"),
                }
            }
            ExprKind::NamedConst { def_id, .. }
                if let Some(constant) =
                    StdConstant::parse(&std_key(self.resolver.tcx, *def_id)) =>
            {
                ExpressionKind::Literal(Literal::Std(constant))
            }
            // A constant of `NonZero`'s, `Wrapping`'s or `Saturating`'s is its integer, evaluated.
            ExprKind::NamedConst { def_id, args, .. }
                if let Some(constant) = self
                    .non_zero_constant(*def_id, args, expr.ty, span)
                    .or_else(|| self.wrapped_constant(*def_id, args, expr.ty, span)) =>
            {
                constant
            }
            ExprKind::NamedConst { def_id, args, .. } => {
                match self
                    .evaluated_scalar(*def_id, args, expr.ty, span)
                    .or_else(|| self.evaluated_text(*def_id, args, expr.ty, span))
                {
                    Some(literal) => ExpressionKind::Literal(literal),
                    None => match self.evaluated_value(*def_id, args, expr.ty, span) {
                        Some(value) => return value,
                        None => {
                            let named = self.resolver.tcx.def_path_str(*def_id);
                            return self.unresolved(id, &format!("the constant `{named}`"));
                        }
                    },
                }
            }
            ExprKind::ZstLiteral { .. } => return self.function_item(id, expr.ty, span),
            // A function a local holds is the function again, made for this use.
            ExprKind::VarRef { .. } | ExprKind::UpvarRef { .. }
                if self.tracked_function(expr.ty) && !self.assigned.contains(&id) =>
            {
                return self.function_item(id, expr.ty, span);
            }
            ExprKind::VarRef { id: var } => match self.local(*var) {
                Some(local) => ExpressionKind::Local(local),
                None => return self.unresolved(id, "a variable bound by an unresolved pattern"),
            },
            ExprKind::UpvarRef { var_hir_id, .. } => match self.local(*var_hir_id) {
                Some(local) => ExpressionKind::Local(local),
                None => return self.unresolved(id, "an unresolved closure capture"),
            },
            ExprKind::StaticRef { def_id, .. } => match self.resolver.symbol_of(*def_id) {
                Some(symbol) => ExpressionKind::Static(symbol),
                None => return self.unresolved(id, "an unresolved static item"),
            },
            // An inline constant is the value it evaluates to: a scalar as itself, and any other
            // as its body, which nothing it runs can tell from a value made once.
            ExprKind::ConstBlock { did, args } => {
                match self.evaluated_scalar(*did, args, expr.ty, span) {
                    Some(literal) => ExpressionKind::Literal(literal),
                    None => return self.inline_constant(id, *did),
                }
            }
            ExprKind::Unary { op, arg } => ExpressionKind::Unary {
                op: match op {
                    UnOp::Not => UnaryOp::Not,
                    UnOp::Neg => UnaryOp::Neg,
                    UnOp::PtrMetadata => return self.unresolved(id, "pointer metadata"),
                },
                operand: Box::new(self.expr(*arg)),
                caller: (matches!(op, UnOp::Neg)
                    && matches!(thir[*arg].ty.kind(), TyKind::Int(_))
                    && self
                        .resolver
                        .decided_for(self.owner.expect_local())
                        .overflow
                        .checks())
                .then(|| self.caller(span)),
            },
            ExprKind::Cast { source } => match self
                .erased_slice_cast(*source, expr.ty, span)
                .or_else(|| self.wrapping_cast(*source, expr.ty, span))
            {
                Some(made) => made,
                None => ExpressionKind::Cast(Box::new(self.expr(*source))),
            },
            ExprKind::PointerCoercion { cast, source, .. } => match cast {
                PointerCoercion::Unsize
                    if span.from_expansion() && self.derived_debug_field(id) =>
                {
                    return self.expr(*source);
                }
                PointerCoercion::Unsize if contains_dynamic(expr.ty) => ExpressionKind::Coerce {
                    kind: self.trait_object_coercion(thir[*source].ty, expr.ty, span),
                    operand: Box::new(self.expr(*source)),
                },
                PointerCoercion::Unsize => ExpressionKind::Coerce {
                    kind: CoercionKind::Unsize,
                    operand: Box::new(self.expr(*source)),
                },
                PointerCoercion::ReifyFnPointer(_) => {
                    self.note_reified(*source);
                    ExpressionKind::Coerce {
                        kind: CoercionKind::ReifyFunctionPointer {
                            worker: self.reified_worker(expr.ty, *source, span),
                        },
                        operand: Box::new(self.expr(*source)),
                    }
                }
                PointerCoercion::ClosureFnPointer(_) => {
                    let operand = self.closure_pointer_operand(*source, expr.ty, span);
                    // rustc's pointer to such a closure hands it no location, and the program
                    // crashes when it calls it.
                    if let Type::Function { caller, .. } = &operand.ty
                        && caller.tracks()
                    {
                        self.resolver.error(
                            span,
                            "rydshift: a `#[track_caller]` closure made a function pointer, which Rust compiles into a program that crashes when it calls it",
                        );
                    }
                    ExpressionKind::Coerce {
                        kind: CoercionKind::ClosureFunctionPointer {
                            worker: self.reified_worker(expr.ty, *source, span),
                        },
                        operand: Box::new(operand),
                    }
                }
                PointerCoercion::UnsafeFnPointer => ExpressionKind::Coerce {
                    kind: CoercionKind::UnsafeFunctionPointer,
                    operand: Box::new(self.expr(*source)),
                },
                // A `*mut T` is the `*const T` it is read as.
                PointerCoercion::MutToConstPointer => {
                    ExpressionKind::Cast(Box::new(self.expr(*source)))
                }
                PointerCoercion::ArrayToPointer => {
                    return self.unresolved(id, "a raw pointer coercion");
                }
            },
            ExprKind::Binary { op, lhs, rhs } => match binary_op(*op) {
                Some(op) => {
                    let wanted = match op {
                        BinaryOp::Eq | BinaryOp::Ne => Some(StdTrait::PartialEq),
                        BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                            Some(StdTrait::PartialOrd)
                        }
                        BinaryOp::Add | BinaryOp::Mul => Some(StdTrait::Binary(op)),
                        BinaryOp::Sub
                        | BinaryOp::Div
                        | BinaryOp::Rem
                        | BinaryOp::BitAnd
                        | BinaryOp::BitOr
                        | BinaryOp::BitXor
                        | BinaryOp::Shl
                        | BinaryOp::Shr => None,
                    };
                    let proof = wanted
                        .map(|wanted| self.prove(wanted, thir[*lhs].ty, &[thir[*rhs].ty], span));
                    ExpressionKind::Binary {
                        op,
                        lhs: Box::new(self.expr(*lhs)),
                        rhs: Box::new(self.expr(*rhs)),
                        proof: proof.map(Box::new),
                        caller: binary_panics(
                            op,
                            thir[*lhs].ty,
                            self.resolver
                                .decided_for(self.owner.expect_local())
                                .overflow,
                        )
                        .then(|| self.caller(span)),
                    }
                }
                None => return self.unresolved(id, "this operator"),
            },
            ExprKind::LogicalOp { op, lhs, rhs } => ExpressionKind::Logical {
                op: match op {
                    ThirLogicalOp::And => LogicalOp::And,
                    ThirLogicalOp::Or => LogicalOp::Or,
                },
                lhs: Box::new(self.expr(*lhs)),
                rhs: Box::new(self.expr(*rhs)),
            },
            ExprKind::Let { expr: value, pat } => {
                let scrutinee = self.expr(*value);
                let pattern = self.pattern(pat);
                self.record_bound_parts(pat, *value);
                let consumed = self.pattern_consumes(pat);
                let scrutinee = Box::new(self.matched(*value, scrutinee, [&pattern], consumed));
                ExpressionKind::Let { scrutinee, pattern }
            }
            ExprKind::Call {
                fun, args, fn_span, ..
            } => return self.call(id, *fun, args, *fn_span),
            ExprKind::Closure(closure) => return self.closure(id, closure),
            ExprKind::Yield { value } => ExpressionKind::Yield(Box::new(self.expr(*value))),
            ExprKind::If { .. }
            | ExprKind::Match { .. }
            | ExprKind::Block { .. }
            | ExprKind::Assign { .. }
            | ExprKind::AssignOp { .. }
            | ExprKind::Return { .. }
            | ExprKind::Loop { .. }
            | ExprKind::Break { .. }
            | ExprKind::Continue { .. } => {
                return self.control_expression(id, copied_place);
            }
            // A reborrow of a reference as mutable as itself is the reference, and a shared borrow
            // of a trait object, or of a reference to one, is that object: `&*shape` is `shape`.
            // A `&mut` of either is a borrow of its place, as of a box of one.
            ExprKind::Borrow { borrow_kind, arg } if dynamic_behind_references(thir[*arg].ty) => {
                let mutable = matches!(borrow_kind, BorrowKind::Mut { .. });
                return self.object_borrowed(*arg, mutable, expr.ty, span);
            }
            ExprKind::Borrow { borrow_kind, arg } => {
                let mutable = matches!(borrow_kind, BorrowKind::Mut { .. });
                self.note_sliced(*arg, mutable);
                let place = Box::new(self.place_operand(*arg));
                // The borrow is found by its span, so it and the borrow share one.
                let borrowed = Expression {
                    kind: ExpressionKind::Borrow { mutable, place },
                    ty: self.ty(expr.ty, span),
                    span: self.resolver.span(span),
                };
                self.record_borrowed_part(*arg, borrowed.span, span);
                // A promoted part of a temporary, as `&CONSTANT.field`, lies in the constant the
                // whole is promoted to.
                if let ExpressionKind::Borrow { place, .. } = &borrowed.kind
                    && (rydshift_ir::places::temporary(place)
                        || rydshift_ir::places::temporary_root(place).is_some())
                    && self.promoted(span)
                    && let Some(size) = if rydshift_ir::places::temporary(place) {
                        self.size_of(thir[*arg].ty)
                    } else {
                        self.within(*arg).map(|within| within.size)
                    }
                {
                    self.promoted_borrows
                        .push(rydshift_ir::body::PromotedBorrow {
                            span: borrowed.span,
                            size,
                        });
                }
                return borrowed;
            }
            ExprKind::Deref { .. }
                if let Some(def_id) = static_mut_place(self.resolver.tcx, thir, expr) =>
            {
                match self.resolver.symbol_of(def_id) {
                    Some(symbol) => ExpressionKind::StaticMut(symbol),
                    None => return self.unresolved(id, "an unresolved static item"),
                }
            }
            // A part of a local a closure took for its own is that closure's local.
            ExprKind::Field { .. } | ExprKind::Deref { .. }
                if let Some(local) = self.captured_place(id) =>
            {
                ExpressionKind::Local(local)
            }
            ExprKind::Deref { arg } if thir[*arg].ty.is_raw_ptr() => {
                ExpressionKind::Deref(Box::new(self.pointer_reference(id, *arg)))
            }
            ExprKind::Deref { arg } => ExpressionKind::Deref(Box::new(self.place_operand(*arg))),
            ExprKind::RawBorrow { mutability, arg } => {
                self.note_sliced(*arg, mutability.is_mut());
                let place = self.raw_place(*arg);
                ExpressionKind::Coerce {
                    kind: CoercionKind::ReferencePointer {
                        within: self.within(place),
                    },
                    operand: Box::new(self.raw_borrowed(place, mutability.is_mut(), span)),
                }
            }
            ExprKind::Tuple { .. }
            | ExprKind::Array { .. }
            | ExprKind::Repeat { .. }
            | ExprKind::Adt(_)
            | ExprKind::Field { .. } => {
                return self.aggregate_expression(id, copied_place);
            }
            ExprKind::Index { lhs, index } => index_expression(self, id, (*lhs, *index), span),
            _ => return self.unresolved(id, "this expression"),
        };
        let expression = Expression {
            kind,
            ty: self.ty(expr.ty, span),
            span: self.resolver.span(span),
        };
        // An index's layout is found by the span of the index.
        let indexed = matches!(expression.kind, ExpressionKind::Index { .. });
        self.claim_pending(mark, indexed.then_some(expression.span));
        if copied_place {
            Expression {
                ty: expression.ty.clone(),
                span: expression.span,
                kind: ExpressionKind::Copy {
                    operand: Box::new(expression),
                    bound_parts: self.copy_bound_parts(expr.ty, span),
                },
            }
        } else {
            expression
        }
    }
}
