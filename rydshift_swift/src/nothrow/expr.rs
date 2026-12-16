//! Expression-level non-throwing predicate for `nothrow` inference.

use rustc_hash::FxHashSet;
use rydshift_ir::body::Statement;
use rydshift_ir::call::CallItem;
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::{Expression, ExpressionKind, LoopSource, RepeatedValue};
use rydshift_ir::operator::{BinaryOp, Overflow, UnaryOp};
use rydshift_ir::std_item::hint::HintFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::num::{NumFunction, Numeric};
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{ArrayLength, Type};

use crate::calls::numbers::throws as num_method_throws;
use crate::index::CrateIndex;

fn is_primitive_cast_type(ty: &Type) -> bool {
    matches!(ty, Type::Int(_) | Type::Float(_) | Type::Bool | Type::Char)
}

pub(super) fn expr_is_nothrow(
    expr: &Expression,
    overflow: Overflow,
    index: &CrateIndex<'_>,
    nothrow: &FxHashSet<SymbolId>,
) -> bool {
    match &expr.kind {
        ExpressionKind::Literal(_) | ExpressionKind::Local(_) | ExpressionKind::Continue { .. } => {
            true
        }
        ExpressionKind::Scope { value, .. }
        | ExpressionKind::Temporary { value, .. }
        | ExpressionKind::Labelled { body: value, .. }
        | ExpressionKind::TupleField { base: value, .. }
        | ExpressionKind::Field { base: value, .. }
        | ExpressionKind::StdField { base: value, .. } => {
            expr_is_nothrow(value, overflow, index, nothrow)
        }
        ExpressionKind::Deref(base) => {
            matches!(base.ty, Type::Reference { .. })
                && expr_is_nothrow(base, overflow, index, nothrow)
        }
        ExpressionKind::Borrow { place, .. } => place_is_nothrow(place, overflow, index, nothrow),
        ExpressionKind::Copy {
            operand,
            bound_parts,
        } => bound_parts.is_empty() && expr_is_nothrow(operand, overflow, index, nothrow),
        ExpressionKind::Cast(operand) => {
            is_primitive_cast_type(&operand.ty)
                && is_primitive_cast_type(&expr.ty)
                && expr_is_nothrow(operand, overflow, index, nothrow)
        }
        ExpressionKind::Unary { op, operand, .. } => {
            let op_ok = match (op, operand.ty.peel_references()) {
                (UnaryOp::Not, Type::Bool | Type::Int(_)) => true,
                (UnaryOp::Neg, Type::Float(_)) => true,
                (UnaryOp::Neg, Type::Int(_)) => !overflow.checks(),
                _ => false,
            };
            op_ok && expr_is_nothrow(operand, overflow, index, nothrow)
        }
        ExpressionKind::Binary {
            op,
            lhs,
            rhs,
            proof,
            ..
        } => {
            proof.is_none()
                && binary_op_is_nothrow(
                    *op,
                    lhs.ty.peel_references(),
                    rhs.ty.peel_references(),
                    overflow,
                )
                && expr_is_nothrow(lhs, overflow, index, nothrow)
                && expr_is_nothrow(rhs, overflow, index, nothrow)
        }
        ExpressionKind::Logical { lhs, rhs, .. } => {
            expr_is_nothrow(lhs, overflow, index, nothrow)
                && expr_is_nothrow(rhs, overflow, index, nothrow)
        }
        ExpressionKind::Let { scrutinee, .. } => {
            expr_is_nothrow(scrutinee, overflow, index, nothrow)
        }
        ExpressionKind::Block(block) => {
            block.statements.iter().all(|stmt| match stmt {
                Statement::Let { initializer, .. } => initializer
                    .as_ref()
                    .is_none_or(|init| expr_is_nothrow(init, overflow, index, nothrow)),
                Statement::Expression(inner) => expr_is_nothrow(inner, overflow, index, nothrow),
            }) && block
                .tail
                .as_ref()
                .is_none_or(|tail| expr_is_nothrow(tail, overflow, index, nothrow))
        }
        ExpressionKind::If {
            condition,
            then,
            otherwise,
            ..
        } => {
            expr_is_nothrow(condition, overflow, index, nothrow)
                && expr_is_nothrow(then, overflow, index, nothrow)
                && otherwise
                    .as_ref()
                    .is_none_or(|alt| expr_is_nothrow(alt, overflow, index, nothrow))
        }
        ExpressionKind::Match { scrutinee, arms } => {
            expr_is_nothrow(scrutinee, overflow, index, nothrow)
                && arms.iter().all(|arm| {
                    arm.guard
                        .as_ref()
                        .is_none_or(|guard| expr_is_nothrow(guard, overflow, index, nothrow))
                        && expr_is_nothrow(&arm.body, overflow, index, nothrow)
                })
        }
        ExpressionKind::Loop { body, source, .. } => {
            *source == LoopSource::Loop && expr_is_nothrow(body, overflow, index, nothrow)
        }
        ExpressionKind::For {
            item,
            iterable,
            body,
            iterator,
            ..
        } => {
            iterator.is_none()
                && item.pattern.is_none()
                && direct_integer_range_is_nothrow(iterable, &item.ty, overflow, index, nothrow)
                && expr_is_nothrow(body, overflow, index, nothrow)
        }
        ExpressionKind::Break { value, .. } | ExpressionKind::Return(value) => value
            .as_ref()
            .is_none_or(|inner| expr_is_nothrow(inner, overflow, index, nothrow)),
        ExpressionKind::Assign { target, value } => {
            place_is_nothrow(target, overflow, index, nothrow)
                && expr_is_nothrow(value, overflow, index, nothrow)
        }
        ExpressionKind::AssignOp {
            op, target, value, ..
        } => {
            binary_op_is_nothrow(
                *op,
                target.ty.peel_references(),
                value.ty.peel_references(),
                overflow,
            ) && place_is_nothrow(target, overflow, index, nothrow)
                && expr_is_nothrow(value, overflow, index, nothrow)
        }
        ExpressionKind::Tuple(parts) | ExpressionKind::Array(parts) => parts
            .iter()
            .all(|part| expr_is_nothrow(part, overflow, index, nothrow)),
        ExpressionKind::Repeat {
            value,
            length,
            bound_parts,
            each,
        } => {
            bound_parts.is_empty()
                && *each == RepeatedValue::Copied
                && matches!(length, ArrayLength::Constant(_))
                && expr_is_nothrow(value, overflow, index, nothrow)
        }
        ExpressionKind::Adt {
            destructor,
            fields,
            base,
            bound_parts,
            proofs,
            ..
        } => {
            destructor.is_none()
                && bound_parts.is_empty()
                && proofs.is_empty()
                && fields
                    .iter()
                    .all(|(_, field)| expr_is_nothrow(field, overflow, index, nothrow))
                && base
                    .as_ref()
                    .is_none_or(|base_expr| expr_is_nothrow(base_expr, overflow, index, nothrow))
        }
        ExpressionKind::StdAdt {
            constructor,
            fields,
        } => {
            matches!(
                constructor,
                StdConstructor::OptionSome
                    | StdConstructor::OptionNone
                    | StdConstructor::ResultOk
                    | StdConstructor::ResultErr
            ) && fields
                .iter()
                .all(|field| expr_is_nothrow(field, overflow, index, nothrow))
        }
        ExpressionKind::Range { start, end } => {
            expr_is_nothrow(start, overflow, index, nothrow)
                && expr_is_nothrow(end, overflow, index, nothrow)
        }
        ExpressionKind::Call { call, arguments } => {
            if call.provided.is_some() || call.caller.is_some() {
                return false;
            }
            let callee_ok = match &call.item {
                CallItem::Function(symbol) => nothrow.contains(symbol),
                CallItem::Std(StdItem::Hint(HintFunction::BlackBox | HintFunction::SpinLoop))
                | CallItem::Std(StdItem::Range(RangeFunction::Inclusive))
                | CallItem::Std(StdItem::Num(NumFunction::Ascii(_)))
                | CallItem::Std(StdItem::Num(NumFunction::ParseIntErrorKind)) => true,
                CallItem::Std(StdItem::Num(NumFunction::Method(numeric, method))) => {
                    let effective = match numeric {
                        Numeric::Int(_) if !overflow.checks() => {
                            method.without_overflow_checks().unwrap_or(*method)
                        }
                        Numeric::Int(_) | Numeric::Float(_) => *method,
                    };
                    !num_method_throws(*numeric, effective)
                }
                _ => false,
            };
            callee_ok
                && arguments
                    .iter()
                    .all(|arg| expr_is_nothrow(arg, overflow, index, nothrow))
        }
        _ => false,
    }
}

fn place_is_nothrow(
    place: &Expression,
    overflow: Overflow,
    index: &CrateIndex<'_>,
    nothrow: &FxHashSet<SymbolId>,
) -> bool {
    match &place.kind {
        ExpressionKind::Local(_) => true,
        ExpressionKind::Field { base, .. }
        | ExpressionKind::TupleField { base, .. }
        | ExpressionKind::StdField { base, .. } => place_is_nothrow(base, overflow, index, nothrow),
        ExpressionKind::Deref(base) => {
            matches!(base.ty, Type::Reference { .. })
                && expr_is_nothrow(base, overflow, index, nothrow)
        }
        _ => false,
    }
}

fn binary_op_is_nothrow(op: BinaryOp, lhs: &Type, rhs: &Type, overflow: Overflow) -> bool {
    match (lhs, rhs) {
        (Type::Float(_), Type::Float(_)) => matches!(
            op,
            BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::Rem
                | BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge
        ),
        (Type::Bool, Type::Bool) => matches!(
            op,
            BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
                | BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge
        ),
        (Type::Char, Type::Char) => matches!(
            op,
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge
        ),
        (Type::Int(_), Type::Int(_)) => match op {
            BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => true,
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Shl | BinaryOp::Shr => {
                !overflow.checks()
            }
            BinaryOp::Div | BinaryOp::Rem => matches!(overflow, Overflow::Unchecked),
        },
        _ => false,
    }
}

fn direct_integer_range_is_nothrow(
    iterable: &Expression,
    item_ty: &Type,
    overflow: Overflow,
    index: &CrateIndex<'_>,
    nothrow: &FxHashSet<SymbolId>,
) -> bool {
    let Type::Int(int) = item_ty else {
        return false;
    };
    let unwrapped = match &iterable.kind {
        ExpressionKind::Scope { value, .. } => value.as_ref(),
        _ => iterable,
    };
    match &unwrapped.kind {
        ExpressionKind::Range { start, end } => {
            start.ty == Type::Int(*int)
                && end.ty == Type::Int(*int)
                && expr_is_nothrow(start, overflow, index, nothrow)
                && expr_is_nothrow(end, overflow, index, nothrow)
        }
        ExpressionKind::Call { call, arguments }
            if matches!(
                call.item,
                CallItem::Std(StdItem::Range(RangeFunction::Inclusive))
            ) && arguments.len() == 2 =>
        {
            let (Some(start), Some(end)) = (arguments.first(), arguments.get(1)) else {
                return false;
            };
            start.ty == Type::Int(*int)
                && end.ty == Type::Int(*int)
                && expr_is_nothrow(start, overflow, index, nothrow)
                && expr_is_nothrow(end, overflow, index, nothrow)
        }
        _ => false,
    }
}
