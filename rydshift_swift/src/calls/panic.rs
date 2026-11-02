//! What `panic!`, `unreachable!` and the process's own ends call.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::format::Placeholder;
use rydshift_ir::std_item::panic::PanicFunction;
use rydshift_ir::symbol::SpanId;

use super::fmt::placeholder;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};

/// A panic with the text `message`.
fn raised(message: &str, location: SwiftExpression) -> SwiftExpression {
    Runtime::Panics
        .value()
        .member("raise")
        .call_with(vec![
            Argument::unlabelled(SwiftExpression::Literal(Literal::String(
                message.to_owned(),
            ))),
            Argument {
                label: Some("at".to_owned()),
                value: location,
            },
        ])
        .tried()
}

const UNREACHABLE: &str = "internal error: entered unreachable code";

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn panic_call(
        &mut self,
        function: PanicFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let location = match call.caller {
            Some(caller) => Some(self.caller_location(caller, span)?),
            None => None,
        };
        match function {
            PanicFunction::Format | PanicFunction::Message => {
                let message = self.one(arguments, span, out)?;
                let Some(location) = location else {
                    self.module
                        .error(span, "rydshift: a panic without its caller location");
                    return None;
                };
                Some(
                    Runtime::Panics
                        .value()
                        .member("raise")
                        .call_with(vec![
                            Argument::unlabelled(message),
                            Argument {
                                label: Some("at".to_owned()),
                                value: location,
                            },
                        ])
                        .tried(),
                )
            }
            PanicFunction::Explicit => {
                let Some(location) = location else {
                    self.module
                        .error(span, "rydshift: a panic without its caller location");
                    return None;
                };
                Some(raised("explicit panic", location))
            }
            // Code its author promised is never reached, which Rust does not check: no panic.
            PanicFunction::Unreachable => Some(
                Runtime::Panics
                    .value()
                    .member("unreachableUnchecked")
                    .call(Vec::new()),
            ),
            PanicFunction::Display | PanicFunction::UnreachableDisplay => {
                let Some(proof) = call.proofs.first() else {
                    self.module.error(
                        span,
                        "rydshift: a displayed panic without its `Display` impl",
                    );
                    return None;
                };
                let witness = self.witness(proof, span)?;
                let value = self.one(arguments, span, out)?;
                let ty = &proof.trait_ref.self_ty;
                let argument = self.fmt_argument(&witness, value, ty, span, out)?;
                let mut pieces = Vec::new();
                if function == PanicFunction::UnreachableDisplay {
                    pieces.push(Runtime::Piece.value().member("literal").call(vec![
                        SwiftExpression::Literal(Literal::String(format!("{UNREACHABLE}: "))),
                    ]));
                }
                pieces.push(placeholder(&Placeholder {
                    argument: 0,
                    fill: ' ',
                    align: None,
                    sign_plus: false,
                    sign_minus: false,
                    alternate: false,
                    zero_pad: false,
                    debug_hex: None,
                    width: None,
                    precision: None,
                }));
                let message = Runtime::Arguments.value().call(vec![
                    SwiftExpression::Array(pieces),
                    SwiftExpression::Array(vec![argument]),
                ]);
                let Some(location) = location else {
                    self.module
                        .error(span, "rydshift: a panic without its caller location");
                    return None;
                };
                Some(
                    Runtime::Panics
                        .value()
                        .member("raise")
                        .call_with(vec![
                            Argument::unlabelled(message),
                            Argument {
                                label: Some("at".to_owned()),
                                value: location,
                            },
                        ])
                        .tried(),
                )
            }
            PanicFunction::Exit => {
                let code = self.one(arguments, span, out)?;
                Some(Runtime::Io.value().member("exit").call(vec![code]))
            }
            PanicFunction::Abort => Some(Runtime::Io.value().member("abort").call(Vec::new())),
            PanicFunction::AssertFailed => {
                let Some(location) = location else {
                    self.module
                        .error(span, "rydshift: a panic without its caller location");
                    return None;
                };
                self.assert_failed(call, arguments, location, span, out)
            }
        }
    }

    /// `assert_failed(kind, &left, &right, message)`: the runtime's panic of a failed comparison,
    /// `kind`, with each side written by its `Debug`, the first two proofs of the call.
    fn assert_failed(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        location: SwiftExpression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ([kind, left, right, message], [left_proof, right_proof, ..]) =
            (arguments, call.proofs.as_slice())
        else {
            self.module.error(
                span,
                "rydshift: a failed comparison without its sides, its message and their `Debug`",
            );
            return None;
        };
        let values = self.operands([kind, left, right, message].into_iter(), out)?;
        let Ok([kind_value, left_value, right_value, message_value]) =
            <[SwiftExpression; 4]>::try_from(values)
        else {
            self.module
                .error(span, "rydshift: a failed comparison's operands were lost");
            return None;
        };
        let left_witness = self.witness(left_proof, span)?;
        let right_witness = self.witness(right_proof, span)?;
        let left_argument = self.fmt_argument(
            &left_witness,
            left_value,
            &left_proof.trait_ref.self_ty,
            span,
            out,
        )?;
        let right_argument = self.fmt_argument(
            &right_witness,
            right_value,
            &right_proof.trait_ref.self_ty,
            span,
            out,
        )?;
        Some(
            Runtime::Panics
                .value()
                .member("assertFailed")
                .call_with(vec![
                    Argument::unlabelled(kind_value),
                    Argument::unlabelled(left_argument),
                    Argument::unlabelled(right_argument),
                    Argument::unlabelled(message_value),
                    Argument {
                        label: Some("at".to_owned()),
                        value: location,
                    },
                ])
                .tried(),
        )
    }
}
