//! Direct C-style `for` loop lowering for integer ranges and plain arrays/vectors.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::CallItem;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::Param;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::symbol::{SpanId, TargetId};
use rydshift_ir::types::{IntType, Type};

use super::TsCodegen;
use crate::body::Dest;
use crate::decisions::IntegerHolding;
use crate::expressions::properties::is_constant;
use crate::runtime::RuntimeValue;
use crate::runtime::javascript::ArrayMember;
use crate::runtime::vec::VecMethod;

/// How an integer range cursor steps in a direct `for` loop.
#[derive(Clone, Copy)]
enum StepKind {
    Number,
    Bigint,
}

fn direct_step(int: IntType, holding: IntegerHolding) -> Option<StepKind> {
    match int {
        IntType::I8 | IntType::I16 | IntType::I32 | IntType::U8 | IntType::U16 | IntType::U32 => {
            Some(StepKind::Number)
        }
        IntType::Isize | IntType::Usize => match holding {
            IntegerHolding::Number => Some(StepKind::Number),
            IntegerHolding::Bigint => Some(StepKind::Bigint),
            IntegerHolding::Exact => None,
        },
        IntType::I64 | IntType::U64 | IntType::I128 | IntType::U128 => match holding {
            IntegerHolding::Number => None,
            IntegerHolding::Exact | IntegerHolding::Bigint => Some(StepKind::Bigint),
        },
    }
}

fn unwrap_scope(expression: &Expression) -> &Expression {
    match &expression.kind {
        ExpressionKind::Scope { value, .. } => unwrap_scope(value),
        _ => expression,
    }
}

fn direct_range(iterable: &Expression) -> Option<(&Expression, &Expression, bool)> {
    match &unwrap_scope(iterable).kind {
        ExpressionKind::Range { start, end } => Some((start, end, false)),
        ExpressionKind::Call { call, arguments }
            if matches!(
                call.item,
                CallItem::Std(StdItem::Range(RangeFunction::Inclusive))
            ) && arguments.len() == 2 =>
        {
            Some((arguments.first()?, arguments.get(1)?, true))
        }
        _ => None,
    }
}

fn direct_array_element(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Reference {
            mutable: false,
            pointee,
        } => match pointee.as_ref() {
            Type::Std(StdType::Vec, arguments) => arguments.first(),
            Type::Array { element, .. } => Some(element),
            _ => None,
        },
        Type::Std(StdType::Vec, arguments) => arguments.first(),
        Type::Array { element, .. } => Some(element),
        _ => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// Emits a direct C-style `for` loop when `iterable` is an inline integer range (`a..b` or
    /// `a..=b`) or a plain JS array (`&Vec<T>`, `&[T; N]`, or non-droppable `Vec<T>` / `[T; N]`).
    /// Returns `true` if the loop was emitted.
    pub(super) fn try_fast_for_loop(
        &self,
        id: TargetId,
        item: &Param,
        (iterable, looped): (&Expression, SpanId),
        body: &Expression,
    ) -> bool {
        if self.try_fast_range_loop(id, item, iterable, body) {
            return true;
        }
        self.try_fast_array_loop(id, item, (iterable, looped), body)
    }

    fn try_fast_range_loop(
        &self,
        id: TargetId,
        item: &Param,
        iterable: &Expression,
        body: &Expression,
    ) -> bool {
        let Some((start, end, inclusive)) = direct_range(iterable) else {
            return false;
        };
        let Type::Int(int) = start.ty else {
            return false;
        };
        if end.ty != Type::Int(int) || item.ty != Type::Int(int) {
            return false;
        }
        let Some(step_kind) = direct_step(int, self.held_integers()) else {
            return false;
        };
        let js = &self.js;
        let mut operands = self.operands(&[start, end]).into_iter();
        let (Some(start_expr), Some(end_expr)) = (operands.next(), operands.next()) else {
            return false;
        };
        let end_value = if is_constant(&end_expr) {
            end_expr
        } else {
            let end_name = self.spill("end", end_expr, &end.ty);
            js.ident(&end_name)
        };
        let cursor = self.temp("i");
        let label = self.temp("loop");
        self.break_targets
            .borrow_mut()
            .insert(id, (label.clone(), Dest::Discard));
        let statements = self.bind_item(item, js.ident(&cursor), || {
            self.expression_into(body, &Dest::Discard);
        });
        self.break_targets.borrow_mut().remove(&id);
        let test_op = if inclusive {
            BinaryOperator::LessEqualThan
        } else {
            BinaryOperator::LessThan
        };
        let test = js.binary(js.ident(&cursor), test_op, end_value);
        let one = match step_kind {
            StepKind::Number => js.number(1.0),
            StepKind::Bigint => js.bigint("1"),
        };
        let update = js.assign(
            js.target_ident(&cursor),
            js.binary(js.ident(&cursor), BinaryOperator::Addition, one),
        );
        self.push(js.labeled(
            &label,
            js.for_stmt(&cursor, start_expr, test, update, statements),
        ));
        true
    }

    fn try_fast_array_loop(
        &self,
        id: TargetId,
        item: &Param,
        (iterable, looped): (&Expression, SpanId),
        body: &Expression,
    ) -> bool {
        let Some(element_ty) = direct_array_element(&iterable.ty) else {
            return false;
        };
        // Owned collections whose elements have drop glue need remaining-element drop tracking.
        let owned = !matches!(iterable.ty, Type::Reference { .. });
        if owned && self.needs_drop(element_ty) {
            return false;
        }
        let js = &self.js;
        let compiled = self.compile_expr(iterable);
        // Each element of a borrowed array is lent where it lies, where the crate reads that.
        let (compiled, placed) = if owned {
            (compiled, false)
        } else {
            match self.laid_out_row(compiled, iterable, element_ty, looped) {
                Ok(laid_out) => (laid_out, true),
                Err(compiled) => (compiled, false),
            }
        };
        let array_name = match &compiled {
            JsExpression::Identifier(identifier) => identifier.name.to_string(),
            _ => self.spill("items", compiled, &iterable.ty),
        };
        let len_name = self.temp("len");
        self.push(js.let_decl(
            &len_name,
            None,
            Some(js.member(js.ident(&array_name), ArrayMember::Length.as_str())),
            true,
        ));
        let index = self.temp("i");
        let label = self.temp("loop");
        self.break_targets
            .borrow_mut()
            .insert(id, (label.clone(), Dest::Discard));
        let element = if placed {
            js.call(
                self.runtime_member(RuntimeValue::Vec, VecMethod::IndexMutUnchecked.as_str()),
                [js.ident(&array_name), js.ident(&index)],
            )
        } else {
            js.as_type(
                js.index(js.ident(&array_name), js.ident(&index)),
                self.compile_type(element_ty),
            )
        };
        let statements = self.bind_item(item, element, || {
            self.expression_into(body, &Dest::Discard);
        });
        self.break_targets.borrow_mut().remove(&id);
        let test = js.binary(
            js.ident(&index),
            BinaryOperator::LessThan,
            js.ident(&len_name),
        );
        let update = js.assign(
            js.target_ident(&index),
            js.binary(js.ident(&index), BinaryOperator::Addition, js.number(1.0)),
        );
        self.push(js.labeled(
            &label,
            js.for_stmt(&index, js.number(0.0), test, update, statements),
        ));
        true
    }
}
