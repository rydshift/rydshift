//! A call of a panicking function of the standard library, or of `process::exit` and `abort`:
//! the runtime's panic of the message each makes, handed the location Rust reports.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::panic::PanicFunction;
use rydshift_ir::symbol::{CallerLocation, SpanId};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::fmt::FmtMethod;
use super::super::runtime::process::ProcessMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn panic_std_call(
        &self,
        function: PanicFunction,
        impls: &[Proof],
        mut values: impl Iterator<Item = JsExpression<'a>>,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match function {
            PanicFunction::Format => match values.next() {
                Some(arguments) => js.call(
                    self.runtime(RuntimeValue::PanicArguments),
                    std::iter::once(arguments).chain(self.handed_caller(caller, span)),
                ),
                None => self.rejected(span, "rydshift: formatted panic without arguments"),
            },
            PanicFunction::Message => match values.next() {
                Some(message) => self.literal_panic(message, self.handed_caller(caller, span)),
                None => self.rejected(span, "rydshift: a panic without its message"),
            },
            PanicFunction::AssertFailed => {
                let mut arguments: Vec<_> = values.collect();
                for implementation in impls.iter().take(2) {
                    let Some(record) = self.fmt_record_for_bound(implementation, span) else {
                        return self
                            .rejected(span, "rydshift: assert failure without its Debug impl");
                    };
                    arguments.push(record);
                }
                arguments.extend(self.handed_caller(caller, span));
                self.fmt_call(FmtMethod::AssertFailed, arguments)
            }
            PanicFunction::Exit => self.js.call(
                self.runtime_member(RuntimeValue::Io, ProcessMethod::Exit.as_str()),
                values,
            ),
            PanicFunction::Abort => self.js.call(
                self.runtime_member(RuntimeValue::Io, ProcessMethod::Abort.as_str()),
                values,
            ),
            PanicFunction::Unreachable => self.literal_panic(
                self.js.string("internal error: entered unreachable code"),
                self.handed_caller(caller, span),
            ),
            PanicFunction::Explicit => self.literal_panic(
                self.js.string("explicit panic"),
                self.handed_caller(caller, span),
            ),
            function @ (PanicFunction::Display | PanicFunction::UnreachableDisplay) => {
                let (Some(value), Some(formatter)) = (
                    values.next(),
                    impls
                        .first()
                        .and_then(|bound| self.fmt_formatter(bound, span)),
                ) else {
                    return self.rejected(span, "rydshift: a displayed panic without its value");
                };
                let shown = self.fmt_call(FmtMethod::Render, vec![value, formatter]);
                let message = if function == PanicFunction::UnreachableDisplay {
                    js.binary(
                        js.string("internal error: entered unreachable code: "),
                        BinaryOperator::Addition,
                        shown,
                    )
                } else {
                    shown
                };
                self.formatted_panic(message, self.handed_caller(caller, span))
            }
        }
    }
}
