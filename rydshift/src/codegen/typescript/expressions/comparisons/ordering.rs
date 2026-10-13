//! `Ord` and `Ordering` calls.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::integer::IntMethod;
use super::super::super::runtime::ordering::{OrderingMember, OrderingMethod, TraitMethod};
use crate::ir::call::{Proof, TraitId};
use crate::ir::expression::Expression;
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::cmp::CmpFunction;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn ordering_then(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ordering, OrderingMethod::Then.as_str()),
            values,
        )
    }

    pub(super) fn ordering_then_with(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ordering, OrderingMethod::ThenWith.as_str()),
            values,
        )
    }

    pub(super) fn ordering_reverse(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ordering, OrderingMethod::Reverse.as_str()),
            values,
        )
    }

    pub(super) fn ordering_predicate(
        &self,
        method: OrderingMethod,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ordering, method.as_str()),
            values,
        )
    }

    pub(super) fn ord_bounds(
        &self,
        function: CmpFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (Some(left), Some(right), Some(operand)) =
            (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(span, "rydshift: ordered bounds without two operands");
        };
        let left = self.spill("left", left, &operand.ty);
        let right = self.spill("right", right, &operand.ty);
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::Ord), span) else {
            return js.undefined();
        };
        let ordering = js.call(
            js.member(record, TraitMethod::Cmp.as_str()),
            [js.ident(&left), js.ident(&right)],
        );
        let rejected = if function == CmpFunction::Max {
            OrderingMember::Less
        } else {
            OrderingMember::Greater
        };
        let condition = js.binary(
            ordering,
            BinaryOperator::StrictInequality,
            js.string(rejected.as_str()),
        );
        js.conditional(condition, js.ident(&left), js.ident(&right))
    }

    pub(super) fn ord_method(
        &self,
        function: CmpFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(receiver) = arguments.first() else {
            return self.rejected(span, "rydshift: ordered method without a receiver");
        };
        if let Type::Int(int) = receiver.ty.peel_references() {
            let method = match function {
                CmpFunction::MinMethod => IntMethod::Min,
                CmpFunction::MaxMethod => IntMethod::Max,
                CmpFunction::Clamp => IntMethod::Clamp,
                CmpFunction::Max
                | CmpFunction::Min
                | CmpFunction::PartialLt
                | CmpFunction::PartialLe
                | CmpFunction::PartialGt
                | CmpFunction::PartialGe
                | CmpFunction::PartialCmp
                | CmpFunction::PartialEq
                | CmpFunction::PartialNe
                | CmpFunction::OrdCmp
                | CmpFunction::OrderingThen
                | CmpFunction::OrderingThenWith
                | CmpFunction::OrderingReverse
                | CmpFunction::OrderingIsLt
                | CmpFunction::OrderingIsLe
                | CmpFunction::OrderingIsGt
                | CmpFunction::OrderingIsGe
                | CmpFunction::OrderingIsEq
                | CmpFunction::OrderingIsNe
                | CmpFunction::DiscriminantValue => {
                    return self.rejected(
                        span,
                        "rydshift: non-method comparison used as an ordered method",
                    );
                }
            };
            return js.call(self.int_method(*int, method), values);
        }
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::Ord), span) else {
            return js.undefined();
        };
        let record_name = self.temp("ord");
        self.push(js.let_decl(&record_name, None, Some(record), true));
        let Some(first) = values.next() else {
            return self.rejected(span, "rydshift: ordered method without a value");
        };
        let first_name = self.spill("ordered", first, &receiver.ty);
        let compare = |left, right| {
            js.call(
                js.member(js.ident(&record_name), TraitMethod::Cmp.as_str()),
                [left, right],
            )
        };
        match function {
            CmpFunction::MinMethod | CmpFunction::MaxMethod => {
                let Some(second) = values.next() else {
                    return self.rejected(span, "rydshift: ordered method without an argument");
                };
                let second_name = self.spill("ordered", second, &receiver.ty);
                let ordering = compare(js.ident(&first_name), js.ident(&second_name));
                let keep_first = if function == CmpFunction::MinMethod {
                    OrderingMember::Greater
                } else {
                    OrderingMember::Less
                };
                let condition = js.binary(
                    ordering,
                    BinaryOperator::StrictInequality,
                    js.string(keep_first.as_str()),
                );
                js.conditional(condition, js.ident(&first_name), js.ident(&second_name))
            }
            CmpFunction::Clamp => {
                let (Some(minimum), Some(maximum)) = (values.next(), values.next()) else {
                    return self.rejected(span, "rydshift: clamp without two bounds");
                };
                let minimum = self.spill("minimum", minimum, &receiver.ty);
                let maximum = self.spill("maximum", maximum, &receiver.ty);
                let invalid = js.binary(
                    compare(js.ident(&minimum), js.ident(&maximum)),
                    BinaryOperator::StrictEquality,
                    js.string(OrderingMember::Greater.as_str()),
                );
                let below = js.binary(
                    compare(js.ident(&first_name), js.ident(&minimum)),
                    BinaryOperator::StrictEquality,
                    js.string(OrderingMember::Less.as_str()),
                );
                let above = js.binary(
                    compare(js.ident(&first_name), js.ident(&maximum)),
                    BinaryOperator::StrictEquality,
                    js.string(OrderingMember::Greater.as_str()),
                );
                let clamped = js.conditional(
                    below,
                    js.ident(&minimum),
                    js.conditional(above, js.ident(&maximum), js.ident(&first_name)),
                );
                js.conditional(
                    invalid,
                    js.call(
                        self.runtime(RuntimeValue::Panic),
                        [js.string("clamp bounds are invalid")],
                    ),
                    clamped,
                )
            }
            CmpFunction::Max
            | CmpFunction::Min
            | CmpFunction::PartialLt
            | CmpFunction::PartialLe
            | CmpFunction::PartialGt
            | CmpFunction::PartialGe
            | CmpFunction::PartialCmp
            | CmpFunction::PartialEq
            | CmpFunction::PartialNe
            | CmpFunction::OrdCmp
            | CmpFunction::OrderingThen
            | CmpFunction::OrderingThenWith
            | CmpFunction::OrderingReverse
            | CmpFunction::OrderingIsLt
            | CmpFunction::OrderingIsLe
            | CmpFunction::OrderingIsGt
            | CmpFunction::OrderingIsGe
            | CmpFunction::OrderingIsEq
            | CmpFunction::OrderingIsNe
            | CmpFunction::DiscriminantValue => self.rejected(
                span,
                "rydshift: non-method comparison used as an ordered method",
            ),
        }
    }

    pub(super) fn ord_cmp(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(_) = arguments.first() else {
            return self.rejected(span, "rydshift: comparison without a receiver");
        };
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::Ord), span) else {
            return js.undefined();
        };
        js.call(js.member(record, TraitMethod::Cmp.as_str()), values)
    }
}
