//! What `panic!`, `unreachable!` and the process's own ends call.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::format::Placeholder;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::panic::PanicFunction;
use rydshift_ir::symbol::SpanId;

use super::fmt::placeholder;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};

/// A panic with the text `message`.
fn raised(message: &str) -> SwiftExpression {
    Runtime::Panics
        .value()
        .member("raise")
        .call(vec![SwiftExpression::Literal(Literal::String(
            message.to_owned(),
        ))])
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
        match function {
            PanicFunction::Format | PanicFunction::Message => {
                let message = self.one(arguments, span, out)?;
                Some(
                    Runtime::Panics
                        .value()
                        .member("raise")
                        .call(vec![message])
                        .tried(),
                )
            }
            PanicFunction::Explicit => Some(raised("explicit panic")),
            PanicFunction::Unreachable => Some(raised(UNREACHABLE)),
            PanicFunction::Display | PanicFunction::UnreachableDisplay => {
                let Some(proof) = call.proofs.first() else {
                    self.module.error(
                        span,
                        "rydshift: a displayed panic without its `Display` impl",
                    );
                    return None;
                };
                let witness = self.fmt_witness(FmtTrait::Display, proof, span)?;
                let value = self.one(arguments, span, out)?;
                let argument = self.fmt_argument(&witness, value, out);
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
                Some(
                    Runtime::Panics
                        .value()
                        .member("raise")
                        .call(vec![message])
                        .tried(),
                )
            }
            PanicFunction::Exit => {
                let code = self.one(arguments, span, out)?;
                Some(Runtime::Io.value().member("exit").call(vec![code]))
            }
            PanicFunction::Abort => Some(Runtime::Io.value().member("abort").call(Vec::new())),
            PanicFunction::AssertFailed => self
                .module
                .unsupported(Some(span), "a failed `assert_eq!` or `assert_ne!`"),
        }
    }
}
