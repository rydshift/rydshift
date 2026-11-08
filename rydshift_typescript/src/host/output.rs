//! What an operation on the platform gives, as what its binding gives: attempted where it
//! throws, a future where it is a promise, and the value converted otherwise.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::host::HostType;
use rydshift_ir::host::web::{
    Conversion, PromiseGiven, RuntimeOperation, WebClass, WebOperation, WebType,
};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::BrowserFunction;

impl<'a> TsCodegen<'_, 'a> {
    /// The operation's result as the binding's: attempted where it throws, a future where it
    /// is a promise, and raising any exception as a panic otherwise.
    pub(super) fn received_output(
        &self,
        operation: JsExpression<'a>,
        conversion: &Conversion,
        kind: &WebOperation,
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let thunk = |body: JsExpression<'a>| js.arrow_expr(Vec::new(), body);
        match conversion {
            Conversion::Attempt { value, exceptions } => {
                let Some(ok) = self.result_ok_type(output) else {
                    return self
                        .rejected(span, "rydshift: a binding that throws gives no `Result`");
                };
                let settled = self.received(operation, value, &ok, span);
                js.call(
                    self.browser(BrowserFunction::Attempt),
                    [thunk(settled)]
                        .into_iter()
                        .chain(self.caught(exceptions, output, span)),
                )
            }
            Conversion::Promise {
                value,
                exceptions,
                given,
            } => {
                let future_type = match (given, output) {
                    (PromiseGiven::Always, future) => future,
                    (PromiseGiven::WhereShipped, Type::Std(StdType::Option, parts)) => {
                        parts.first().unwrap_or(output)
                    }
                    (PromiseGiven::WhereShipped, other) => other,
                };
                let settled_type = if let Type::Host(host) = future_type
                    && let HostType::Web(WebType::Runtime {
                        class: WebClass::Promise,
                        arguments,
                    }) = &**host
                {
                    arguments.first().cloned().unwrap_or(Type::Unit)
                } else {
                    return self.rejected(span, "rydshift: a promise binding gives no future");
                };
                // A promise that may reject settles to a `Result`; one that may not panics where
                // it rejects.
                let (function, value_type, caught) = match exceptions {
                    Some(exceptions) => match self.result_ok_type(&settled_type) {
                        Some(ok) => (
                            BrowserFunction::PromiseResult,
                            ok,
                            self.caught(exceptions, &settled_type, span),
                        ),
                        None => {
                            return self.rejected(
                                span,
                                "rydshift: a promise that rejects settles to no `Result`",
                            );
                        }
                    },
                    None => (BrowserFunction::Promise, settled_type, None),
                };
                let parameter = self.temp("settled");
                // Typed by the promise the operation gives, where it is passed.
                let settle = js.arrow_expr(
                    vec![JsParam {
                        name: parameter.clone(),
                        ty: None,
                        optional: false,
                    }],
                    self.received(js.ident(&parameter), value, &value_type, span),
                );
                match given {
                    PromiseGiven::Always => js.call(
                        self.browser(function),
                        [thunk(operation), settle].into_iter().chain(caught),
                    ),
                    // `Browser.optionalPromise(() => op, (given) => Browser.promise(given, ..))`.
                    PromiseGiven::WhereShipped => {
                        let given = self.temp("given");
                        let future = js.call(
                            self.browser(function),
                            [js.ident(&given), settle].into_iter().chain(caught),
                        );
                        let make = js.arrow_expr(
                            vec![JsParam {
                                name: given.clone(),
                                ty: None,
                                optional: false,
                            }],
                            future,
                        );
                        js.call(
                            self.browser(BrowserFunction::OptionalPromise),
                            [thunk(operation), make],
                        )
                    }
                }
            }
            Conversion::Present { adt, fields } => {
                let token = self.token(*adt, *fields, span);
                js.conditional(operation, token, js.null())
            }
            Conversion::Same
            | Conversion::Char
            | Conversion::Unit
            | Conversion::Wide { .. }
            | Conversion::Bigint { .. }
            | Conversion::Tuple(_)
            | Conversion::Optional(_)
            | Conversion::Sequence(_)
            | Conversion::Bytes
            | Conversion::Record(_)
            | Conversion::Enumeration { .. }
            | Conversion::Detected { .. }
            | Conversion::Arguments { .. }
            | Conversion::Dictionary { .. }
            | Conversion::Recursive { .. }
            | Conversion::Recurse(_)
            | Conversion::Union { .. }
            | Conversion::Callback { .. }
            | Conversion::Future
            | Conversion::Token(_)
            | Conversion::Entry(_) => {
                // What the runtime gives for a binding of `()` is already `undefined`.
                if matches!(conversion, Conversion::Unit) && !gives_value(kind) {
                    return operation;
                }
                self.received(operation, conversion, output, span)
            }
        }
    }

    /// `T` of `Result<T, E>`.
    fn result_ok_type(&self, ty: &Type) -> Option<Type> {
        match ty {
            Type::Std(StdType::Result, parts) => parts.first().cloned(),
            _ => None,
        }
    }
}

/// Whether the operation gives a value of the platform's: what a binding of `()` makes
/// `undefined`. An assignment gives what was assigned.
fn gives_value(operation: &WebOperation) -> bool {
    match operation {
        WebOperation::Method(_)
        | WebOperation::Getter(_)
        | WebOperation::Setter(_)
        | WebOperation::StaticMethod { .. }
        | WebOperation::StaticGetter { .. }
        | WebOperation::Constructor(_)
        | WebOperation::Global(_)
        | WebOperation::Namespace { .. }
        | WebOperation::Upcast
        | WebOperation::InstanceOf(_)
        | WebOperation::Same
        | WebOperation::Identity
        | WebOperation::Detect(_)
        | WebOperation::Runtime(
            RuntimeOperation::Callback
            | RuntimeOperation::Describe
            | RuntimeOperation::SpawnWorker
            | RuntimeOperation::ReceiveMessage
            | RuntimeOperation::MessagePort,
        ) => true,
        WebOperation::Runtime(
            RuntimeOperation::Revoke
            | RuntimeOperation::Spawn
            | RuntimeOperation::PollPromise
            | RuntimeOperation::PostMessage
            | RuntimeOperation::TerminateWorker,
        ) => false,
    }
}
