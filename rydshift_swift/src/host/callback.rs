//! A closure of Rust's a binding hands the platform: a closure literal of the platform's type, each
//! call an entry into the program through the runtime's `Boundary`, its arguments coming to Rust
//! and its value going back as the binding's conversions say. Behind it is the runtime's
//! `Callback`, which refuses a call Rust would refuse. One the platform calls only during the call
//! is dropped once the call ends; one it keeps, when it lets go of it.

use rydshift_ir::call::Proof;
use rydshift_ir::host::CallbackKind;
use rydshift_ir::host::swift::{Conversion, Delivery};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::APPLE;
use super::conversion::{Handing, callback_signature};
use super::future::PolledBy;
use crate::body::Lowering;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};

/// `RydshiftApple.name` as a value.
fn apple(name: &str) -> Expression {
    Expression::TypeName(SwiftType::named(APPLE, &[name]))
}

impl<'ir> Lowering<'ir, '_> {
    /// The platform's closure of `value`, a `Box<dyn FnMut(A) -> R>` handed to a binding as
    /// `conversion` says, and the name of the closure behind it where it is dropped once the call
    /// ends.
    pub(super) fn callback_argument(
        &mut self,
        conversion: &Conversion,
        value: Expression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<(Expression, Option<String>)> {
        let Conversion::Callback {
            kind,
            delivery,
            arguments,
            output,
        } = conversion
        else {
            self.module.error(
                span,
                "rydshift: a closure handed with no closure's conversion",
            );
            return None;
        };
        let Some((params, given)) = callback_signature(ty) else {
            self.module.error(
                span,
                "rydshift: a closure handed that is no box of a closure",
            );
            return None;
        };
        let kind = match kind {
            CallbackKind::Shared => "shared",
            CallbackKind::Exclusive => "exclusive",
            CallbackKind::Once => "once",
        };
        let callback = self.fresh("callback");
        out.push(Statement::Let {
            name: callback.clone(),
            ty: None,
            value: Some(apple("Callback").call_with(vec![
                Argument::unlabelled(value),
                Argument {
                    label: Some("kind".to_owned()),
                    value: Expression::Implicit(kind.to_owned()),
                },
            ])),
        });
        // What the platform hands the closure, and what Rust is handed of it: what crosses to the
        // main thread is not touched before it is there, where Rust's value is made of it.
        let mut handed = Vec::new();
        let mut rust = Vec::new();
        let mut transported = Vec::new();
        for (conversion, param) in arguments.iter().zip(params) {
            let name = self.fresh("handed");
            handed.push((name.clone(), self.platform_type(conversion, param, span)?));
            let handed_value = Expression::Name(name);
            let reached = match delivery {
                Delivery::During | Delivery::Main => handed_value,
                Delivery::Hopped => {
                    let bound = self.fresh("bound_argument");
                    transported.push(Statement::Let {
                        name: bound.clone(),
                        ty: None,
                        value: Some(apple("MainBound").call(vec![handed_value])),
                    });
                    Expression::name(&bound).member("value")
                }
            };
            rust.push(self.rust_value(conversion, reached, param, span)?);
        }
        let given_name = self.fresh("given");
        let given_rust = Expression::Name(given_name.clone());
        // A future the closure gives is the runtime's future of it.
        let (platform_output, given_value) = match output.as_ref() {
            Conversion::Future => (
                self.future_type(given, proofs, span)?,
                self.future_argument(given_rust, given, proofs, PolledBy::Platform, span)?,
            ),
            conversion @ (Conversion::Same
            | Conversion::Conformer { .. }
            | Conversion::Char
            | Conversion::Unit
            | Conversion::Count
            | Conversion::Text
            | Conversion::Measure
            | Conversion::Optional(_)
            | Conversion::Sequence(_)
            | Conversion::Data
            | Conversion::Raw { .. }
            | Conversion::Cases { .. }
            | Conversion::Record { .. }
            | Conversion::Tuple(_)
            | Conversion::Throws(_)
            | Conversion::Built { .. }
            | Conversion::Callback { .. }) => (
                self.platform_type(conversion, given, span)?,
                self.platform_value(conversion, given_rust, given, Handing::Entry, span)?,
            ),
        };
        let closure = match delivery {
            Delivery::During | Delivery::Main => {
                let body = vec![
                    Statement::Let {
                        name: given_name,
                        ty: Some(self.ty(given, span)?),
                        value: Some(
                            Expression::name(&callback)
                                .member("call")
                                .call(rust)
                                .tried(),
                        ),
                    },
                    Statement::Return(Some(given_value)),
                ];
                Expression::Closure {
                    params: handed,
                    throws: None,
                    output: platform_output.clone(),
                    body: vec![Statement::Return(Some(
                        apple("Boundary")
                            .member("entered")
                            .call(vec![Expression::Closure {
                                params: Vec::new(),
                                throws: Some(panics()),
                                output: platform_output,
                                body,
                            }]),
                    ))],
                }
                .contextual()
            }
            // The platform may call it on another thread: what it hands crosses to the main
            // thread, where the closure runs after what the main thread was asked to run before.
            Delivery::Hopped => {
                let bound = self.fresh("bound");
                out.push(Statement::Let {
                    name: bound.clone(),
                    ty: None,
                    value: Some(apple("MainBound").call(vec![Expression::name(&callback)])),
                });
                let call = Expression::name(&bound)
                    .member("value")
                    .member("call")
                    .call(rust)
                    .tried();
                if matches!(output.as_ref(), Conversion::Unit) {
                    transported.push(Statement::Expression(apple("Boundary").member("hop").call(
                        vec![Expression::Closure {
                            params: Vec::new(),
                            throws: Some(panics()),
                            output: SwiftType::unit(),
                            body: vec![Statement::Expression(call)],
                        }
                        .contextual()],
                    )));
                } else {
                    let body = vec![
                        Statement::Let {
                            name: given_name,
                            ty: Some(self.ty(given, span)?),
                            value: Some(call),
                        },
                        Statement::Return(Some(given_value)),
                    ];
                    transported.push(Statement::Return(Some(
                        apple("Boundary").member("hopReturning").call(vec![
                            Expression::Closure {
                                params: Vec::new(),
                                throws: Some(panics()),
                                output: platform_output.clone(),
                                body,
                            }
                            .contextual(),
                        ]),
                    )));
                }
                Expression::Closure {
                    params: handed,
                    throws: None,
                    output: platform_output,
                    body: transported,
                }
                .contextual()
            }
        };
        let dropped = (*delivery == Delivery::During).then_some(callback);
        Some((closure, dropped))
    }

    /// `given`, the value of a binding's call, once the closures it handed the platform for the
    /// call alone, `during`, are dropped after it.
    pub(super) fn dropped_after(
        &mut self,
        given: Expression,
        during: Vec<String>,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Expression> {
        if during.is_empty() {
            return Some(given);
        }
        // A call that gives `()` is made already; any other's value is held before the drops.
        let held = if *ty == Type::Unit {
            given
        } else {
            self.spill_typed(given, ty, span, out)?
        };
        for callback in during {
            out.push(Statement::Expression(
                Expression::name(&callback)
                    .member("drop")
                    .call(Vec::new())
                    .tried(),
            ));
        }
        Some(held)
    }
}
