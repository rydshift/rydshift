//! `?`: the value it gives, and the failure it returns as what the function gives.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::Proof;
use rydshift_ir::expression::{Expression, TryType};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ResultField;
use super::super::runtime::poll::PollMethod;
use super::super::runtime::trait_records::TraitMethod;

/// Which of the types `?` is made of `ty` is, with the error its `Result` holds.
fn try_type(ty: &Type) -> Option<(TryType, Option<&Type>)> {
    let Type::Std(std_type, arguments) = ty.peel_references() else {
        return None;
    };
    if *std_type == StdType::Option {
        return Some((TryType::Option, None));
    }
    if *std_type == StdType::Result {
        return Some((TryType::Result, arguments.get(1)));
    }
    if *std_type == StdType::ControlFlow {
        return Some((TryType::ControlFlow, arguments.get(1)));
    }
    if *std_type != StdType::Poll {
        return None;
    }
    match try_type(arguments.first()?)? {
        (TryType::Result, error) => Some((TryType::PollResult, error)),
        (TryType::ControlFlow | TryType::Flow, _) => None,
        (TryType::Option, _) => {
            let Some(Type::Std(StdType::Option, held)) = arguments.first() else {
                return None;
            };
            match try_type(held.first()?)? {
                (TryType::Result, error) => Some((TryType::PollOptionResult, error)),
                (
                    TryType::Option
                    | TryType::ControlFlow
                    | TryType::PollResult
                    | TryType::PollOptionResult
                    | TryType::Flow,
                    _,
                ) => None,
            }
        }
        (TryType::PollResult | TryType::PollOptionResult, _) => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn try_expression(
        &self,
        operand: &Expression,
        returns: TryType,
        error_conversion: Option<&Proof>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let value = self.compile_expr(operand);
        let name = self.spill("try", value, &operand.ty);
        let js = &self.js;
        // In a short-circuiting fold an impl writes its own of, what the driver hands as a flow is
        // the fold's result, or what its default makes of it.
        let tried =
            try_type(&operand.ty).or((returns == TryType::Flow).then_some((TryType::Flow, None)));
        let Some((shape, error_type)) = tried else {
            return self.rejected(span, "rydshift: `?` on a type the resolver never hands on");
        };
        match shape {
            // What stops the flow stops the fold, which returns it as its own flow's stop.
            TryType::Flow => {
                let stopped = js.binary(
                    js.member(js.ident(&name), "tag"),
                    BinaryOperator::StrictEquality,
                    js.string("Break"),
                );
                let stop = js.call(
                    self.runtime(RuntimeValue::Stop),
                    [js.member(js.ident(&name), "0")],
                );
                self.push(js.if_stmt(stopped, vec![js.ret(Some(stop))], None));
                js.member(js.ident(&name), "0")
            }
            TryType::Option if returns == TryType::Flow => self.rejected(
                span,
                "rydshift: `?` of an `Option` in a short-circuiting fold",
            ),
            TryType::Option => {
                let failed = js.binary(js.ident(&name), BinaryOperator::StrictEquality, js.null());
                self.push(js.if_stmt(failed, vec![js.ret(Some(js.null()))], None));
                // The payload's type is named: of a type parameter, the narrowed option's
                // payload is a conditional type that names it only once the parameter is known.
                let payload = if let Type::Std(_, arguments) = operand.ty.peel_references() {
                    arguments.first()
                } else {
                    None
                };
                js.call_typed(
                    self.runtime(RuntimeValue::UnwrapSome),
                    payload
                        .map(|payload| self.compile_type(payload))
                        .into_iter()
                        .collect(),
                    [js.ident(&name)],
                )
            }
            TryType::Result | TryType::ControlFlow => {
                let failed = js.not(js.member(js.ident(&name), ResultField::Ok.as_str()));
                let error = js.member(js.ident(&name), ResultField::Error.as_str());
                let residual = self.residual(error, returns, error_conversion, span);
                self.push(js.if_stmt(failed, vec![js.ret(Some(residual))], None));
                js.member(js.ident(&name), ResultField::Value.as_str())
            }
            TryType::PollResult | TryType::PollOptionResult => {
                let (error_method, output_method) = if shape == TryType::PollResult {
                    (PollMethod::ResultError, PollMethod::ResultOutput)
                } else {
                    (
                        PollMethod::OptionResultError,
                        PollMethod::OptionResultOutput,
                    )
                };
                let Some(error_type) = error_type else {
                    return self.rejected(span, "rydshift: `?` on a `Result` without its error");
                };
                let failure = self.spill(
                    "failure",
                    js.call(
                        self.runtime_member(RuntimeValue::Poll, error_method.as_str()),
                        [js.ident(&name)],
                    ),
                    &Type::Std(StdType::Option, Tys::new(vec![error_type.clone()])),
                );
                let error = js.call_typed(
                    self.runtime(RuntimeValue::UnwrapSome),
                    vec![self.compile_type(error_type)],
                    [js.ident(&failure)],
                );
                let residual = self.residual(error, returns, error_conversion, span);
                self.push(js.if_stmt(
                    js.binary(
                        js.ident(&failure),
                        BinaryOperator::StrictInequality,
                        js.null(),
                    ),
                    vec![js.ret(Some(residual))],
                    None,
                ));
                js.call(
                    self.runtime_member(RuntimeValue::Poll, output_method.as_str()),
                    [js.ident(&name)],
                )
            }
        }
    }

    /// The failure `error` as what the function `?` returns from gives: `Err`, or `Err` ready
    /// in a `Poll`, after the conversion of its error where there is one.
    fn residual(
        &self,
        error: JsExpression<'a>,
        returns: TryType,
        error_conversion: Option<&Proof>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let error = match error_conversion {
            Some(conversion) => match self.trait_record(conversion, span) {
                Some(record) => js.call(js.member(record, TraitMethod::From.as_str()), [error]),
                None => return self.rejected(span, "rydshift: `?` conversion without its proof"),
            },
            None => error,
        };
        match returns {
            TryType::Result | TryType::ControlFlow => {
                js.call(self.runtime(RuntimeValue::Err), [error])
            }
            TryType::PollResult => js.call(
                self.runtime_member(RuntimeValue::Poll, PollMethod::ReadyErr.as_str()),
                [error],
            ),
            TryType::PollOptionResult => js.call(
                self.runtime_member(RuntimeValue::Poll, PollMethod::ReadySomeErr.as_str()),
                [error],
            ),
            TryType::Option => self.rejected(
                span,
                "rydshift: `?` returns an error from what gives an `Option`",
            ),
            TryType::Flow => {
                self.rejected(span, "rydshift: `?` of an error in a short-circuiting fold")
            }
        }
    }
}
