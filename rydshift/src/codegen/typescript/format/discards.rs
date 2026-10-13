//! Functions of `Option` and `Result` that discard a value with drop glue. The runtime does
//! not know that glue, so the part is dropped here, once the call is over.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, LogicalOperator, Statement};

use super::super::TsCodegen;
use super::super::place::PatternPlace;
use super::super::runtime::javascript::ResultField;
use crate::codegen::traits::Codegen;
use crate::ir::call::Proof;
use crate::ir::expression::Expression;
use crate::ir::std_item::option_result::OptionResultFunction;
use crate::ir::std_item::{StdItem, StdType};
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

/// What a function discards of what it is given.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Discard {
    /// The error of a `Result` receiver that is an `Err`.
    Error,
    /// The value of a `Result` receiver that is an `Ok`.
    Value,
    /// The payload of an `Option` receiver, unless the function hands it back.
    Filtered,
    /// The second operand, a fallback, when the receiver has a value.
    Fallback,
    /// The second operand when the receiver is `false`.
    Unchosen,
    /// Both `Option` operands, when the function gives back `None`.
    Unpaired,
    /// The fallback of an `Ok`, or the error of an `Err`.
    ValueOrFallback,
}

fn discard(function: OptionResultFunction) -> Option<Discard> {
    if matches!(
        function,
        OptionResultFunction::ResultUnwrap
            | OptionResultFunction::ResultExpect
            | OptionResultFunction::ResultOk
            | OptionResultFunction::ResultUnwrapOrDefault
    ) {
        Some(Discard::Error)
    } else if matches!(
        function,
        OptionResultFunction::ResultUnwrapErr
            | OptionResultFunction::ResultExpectErr
            | OptionResultFunction::ResultErr
    ) {
        Some(Discard::Value)
    } else if matches!(
        function,
        OptionResultFunction::OptionOr
            | OptionResultFunction::OptionUnwrapOr
            | OptionResultFunction::OptionOkOr
            | OptionResultFunction::OptionMapOr
    ) {
        Some(Discard::Fallback)
    } else if matches!(
        function,
        OptionResultFunction::OptionZip | OptionResultFunction::OptionXor
    ) {
        Some(Discard::Unpaired)
    } else if function == OptionResultFunction::OptionFilter {
        Some(Discard::Filtered)
    } else if function == OptionResultFunction::BoolThenSome {
        Some(Discard::Unchosen)
    } else if function == OptionResultFunction::ResultUnwrapOr {
        Some(Discard::ValueOrFallback)
    } else {
        None
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `item` called on operands of which it discards one that has drop glue. None when the
    /// function is not one whose discarded part is known here.
    pub(super) fn discarding_call(
        &self,
        item: StdItem,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let StdItem::OptionResult(function) = item else {
            return None;
        };
        let discarded = discard(function)?;
        let js = &self.js;
        let names: Vec<String> = self
            .operands(arguments)
            .into_iter()
            .zip(arguments)
            .map(|(value, argument)| self.spill("operand", value, &argument.ty))
            .collect();
        let (receiver, receiver_ty) = (names.first()?, &arguments.first()?.ty);
        let place = PatternPlace::Local(receiver.clone());
        let holds_value = || {
            if matches!(receiver_ty, Type::Std(StdType::Result, _)) {
                js.member(js.ident(receiver), ResultField::Ok.as_str())
            } else {
                js.binary(
                    js.ident(receiver),
                    BinaryOperator::StrictInequality,
                    js.null(),
                )
            }
        };
        let part = |index: usize| {
            if let Type::Std(_, parts) = receiver_ty {
                parts.get(index)
            } else {
                None
            }
        };
        let second = || -> Vec<Statement<'a>> {
            names
                .get(1)
                .zip(arguments.get(1))
                .and_then(|(name, argument)| self.drop_call(&argument.ty, js.ident(name)))
                .into_iter()
                .collect()
        };
        let error = || -> Vec<Statement<'a>> {
            part(1)
                .and_then(|ty| {
                    let error = place.clone().field(ResultField::Error.as_str());
                    self.drop_call(ty, error.read(self))
                })
                .into_iter()
                .collect()
        };
        // Whether the second operand goes unused is settled before the call, which may take
        // the receiver apart.
        let unused = match discarded {
            Discard::Fallback => Some(self.spill("unused", holds_value(), &Type::Bool)),
            Discard::Unchosen => {
                Some(self.spill("unused", js.not(js.ident(receiver)), &Type::Bool))
            }
            Discard::Error
            | Discard::Value
            | Discard::Filtered
            | Discard::Unpaired
            | Discard::ValueOrFallback => None,
        };
        let call = self.std_call_with(
            item,
            impls,
            arguments,
            output,
            span,
            names.iter().map(|name| js.ident(name)).collect(),
        );
        let slot = self.temp("v");
        self.push(js.let_decl(&slot, Some(self.compile_type(output)), None, false));
        let mut body = vec![js.expr_stmt(js.assign(js.target_ident(&slot), call))];
        let finalizer: Vec<Statement<'a>> = match discarded {
            Discard::Error => vec![js.if_stmt(js.not(holds_value()), error(), None)],
            Discard::Value => {
                let value = part(0).and_then(|ty| {
                    let value = place.clone().field(ResultField::Value.as_str());
                    self.drop_call(ty, value.read(self))
                });
                vec![js.if_stmt(holds_value(), value.into_iter().collect(), None)]
            }
            Discard::Filtered => {
                // The payload is kept when the function gives the value back.
                let kept = self.temp("kept");
                self.push(js.let_decl(&kept, None, Some(js.bool(false)), false));
                let returned =
                    js.binary(js.ident(&slot), BinaryOperator::StrictInequality, js.null());
                body.push(js.expr_stmt(js.assign(js.target_ident(&kept), returned)));
                let payload = part(0).and_then(|ty| {
                    let payload = place.clone().some_payload(ty.clone());
                    self.drop_call(ty, payload.read(self))
                });
                let held = js.logical(js.not(js.ident(&kept)), LogicalOperator::And, holds_value());
                vec![js.if_stmt(held, payload.into_iter().collect(), None)]
            }
            Discard::Fallback | Discard::Unchosen => {
                let unused = unused?;
                vec![js.if_stmt(js.ident(&unused), second(), None)]
            }
            Discard::Unpaired => {
                // Neither is given back: each is dropped, the receiver first.
                let nothing = js.binary(js.ident(&slot), BinaryOperator::StrictEquality, js.null());
                let mut both: Vec<Statement<'a>> = self
                    .drop_call(receiver_ty, js.ident(receiver))
                    .into_iter()
                    .collect();
                both.extend(second());
                body.push(js.if_stmt(nothing, both, None));
                Vec::new()
            }
            Discard::ValueOrFallback => vec![js.if_stmt(holds_value(), second(), Some(error()))],
        };
        if finalizer.is_empty() {
            for statement in body {
                self.push(statement);
            }
        } else {
            self.push(js.try_finally(body, finalizer));
        }
        Some(js.ident(&slot))
    }
}
