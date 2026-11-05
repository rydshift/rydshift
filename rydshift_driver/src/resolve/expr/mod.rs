//! Expressions.

pub(in crate::resolve) mod aggregate;
mod coercions;
mod control;
mod helpers;
mod tries;

use rustc_hir::def::DefKind;
use rustc_middle::mir::{BorrowKind, UnOp};
use rustc_middle::thir::{ExprId, ExprKind, LogicalOp as ThirLogicalOp};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{TraitRef as RustTraitRef, TyKind};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::operator::{BinaryOp, LogicalOp, UnaryOp};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::constant::StdConstant;

use super::body::BodyResolver;
use super::classify::scan::static_mut_place;
use super::for_loops::looped_under_scopes;
use super::paths::std_key;
use helpers::{
    binary_op, binary_panics, contains_dynamic, dynamic_behind_references, index_expression,
};

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub fn expr(&mut self, id: ExprId) -> Expression {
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
                ExpressionKind::Literal(Literal::ConstParameter(GenericParamId {
                    index: param.index,
                    name: param.name.to_string(),
                    is_self: false,
                }))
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
                            proof: self.resolver.tcx.trait_of_assoc(*def_id).map(|trait_id| {
                                self.selected_proof(
                                    RustTraitRef::from_assoc(self.resolver.tcx, trait_id, args),
                                    span,
                                )
                            }),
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
                    None => {
                        let named = self.resolver.tcx.def_path_str(*def_id);
                        return self.unresolved(id, &format!("the constant `{named}`"));
                    }
                }
            }
            ExprKind::ZstLiteral { .. } => match expr.ty.kind() {
                TyKind::FnDef(def_id, arguments) if self.resolver.is_user(*def_id) => {
                    match self.resolver.symbol_of(*def_id) {
                        // A method of a trait is the method of the impl its arguments select.
                        Some(symbol)
                            if let Some(trait_def) = self.resolver.tcx.trait_of_assoc(*def_id) =>
                        {
                            let arguments = arguments.skip_binder();
                            ExpressionKind::TraitFunction {
                                method: symbol,
                                proof: Box::new(self.selected_proof(
                                    RustTraitRef::from_assoc(
                                        self.resolver.tcx,
                                        trait_def,
                                        arguments,
                                    ),
                                    span,
                                )),
                                own: self.method_arguments(*def_id, arguments, span),
                            }
                        }
                        // A generic function carries the arguments that choose what it is
                        // handed: its dictionaries and the drop glue of its type arguments.
                        Some(symbol)
                            if arguments
                                .skip_binder()
                                .non_erasable_generics()
                                .next()
                                .is_some() =>
                        {
                            let arguments = arguments.skip_binder();
                            ExpressionKind::Function(
                                self.reified_function_call(id, symbol, *def_id, arguments, span),
                            )
                        }
                        Some(symbol) if self.requires_caller(*def_id, arguments.skip_binder()) => {
                            ExpressionKind::Function(self.reified_function_call(
                                id,
                                symbol,
                                *def_id,
                                arguments.skip_binder(),
                                span,
                            ))
                        }
                        Some(symbol) => ExpressionKind::Item(symbol),
                        None => {
                            let signature = self
                                .resolver
                                .tcx
                                .fn_sig(*def_id)
                                .instantiate_identity()
                                .skip_binder();
                            let TyKind::Adt(adt, _) = signature.output().kind() else {
                                return self.unresolved(id, "a local function value");
                            };
                            let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
                                return self.unresolved(id, "a local constructor value");
                            };
                            ExpressionKind::Constructor {
                                symbol,
                                variant: adt.variant_index_with_ctor_id(*def_id).as_usize(),
                                destructor: self.destructor_proofs(
                                    adt.did(),
                                    arguments.skip_binder(),
                                    span,
                                ),
                            }
                        }
                    }
                }
                // A constructor of the standard library's builds its value; any other function
                // is a closure that calls it.
                TyKind::FnDef(def_id, arguments) if !self.resolver.is_user(*def_id) => {
                    let path = super::paths::std_key(self.resolver.tcx, *def_id);
                    match self.constructor_function(&path, expr.ty, span) {
                        Some(constructor) => constructor,
                        None => self.function_value(id, *def_id, arguments.skip_binder()),
                    }
                }
                _ => return self.unresolved(id, "this zero-sized value"),
            },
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
            ExprKind::Cast { source } => ExpressionKind::Cast(Box::new(self.expr(*source))),
            ExprKind::PointerCoercion { cast, source, .. } => match cast {
                PointerCoercion::Unsize
                    if span.from_expansion()
                        && self.standard_trait_object_target(expr.ty)
                        && !self.array_element(id) =>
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
                    let value = self.strip_scopes(*source);
                    self.reified_pointers.insert(value);
                    ExpressionKind::Coerce {
                        kind: CoercionKind::ReifyFunctionPointer,
                        operand: Box::new(self.expr(*source)),
                    }
                }
                PointerCoercion::ClosureFnPointer(_) => ExpressionKind::Coerce {
                    kind: CoercionKind::ClosureFunctionPointer,
                    operand: Box::new(self.expr(*source)),
                },
                PointerCoercion::UnsafeFnPointer => ExpressionKind::Coerce {
                    kind: CoercionKind::UnsafeFunctionPointer,
                    operand: Box::new(self.expr(*source)),
                },
                PointerCoercion::MutToConstPointer | PointerCoercion::ArrayToPointer => {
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
                        proof,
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
            // A borrow of a trait object, or of a reference to one, is that trait object:
            // `&*shape` is `shape`. A box of one is a value of its own and stays borrowed.
            ExprKind::Borrow { arg, .. } if dynamic_behind_references(thir[*arg].ty) => {
                return self.expr(*arg);
            }
            ExprKind::Borrow { borrow_kind, arg } => ExpressionKind::Borrow {
                mutable: match borrow_kind {
                    BorrowKind::Mut { .. } => true,
                    BorrowKind::Shared | BorrowKind::Fake(_) => false,
                },
                place: Box::new(self.place_operand(*arg)),
            },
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
            ExprKind::Deref { arg } => ExpressionKind::Deref(Box::new(self.place_operand(*arg))),
            ExprKind::Tuple { .. }
            | ExprKind::Array { .. }
            | ExprKind::Repeat { .. }
            | ExprKind::Adt(_)
            | ExprKind::Field { .. } => {
                return self.aggregate_expression(id, copied_place);
            }
            ExprKind::Index { lhs, index } => index_expression(self, *lhs, *index, span),
            _ => return self.unresolved(id, "this expression"),
        };
        let expression = Expression {
            kind,
            ty: self.ty(expr.ty, span),
            span: self.resolver.span(span),
        };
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
