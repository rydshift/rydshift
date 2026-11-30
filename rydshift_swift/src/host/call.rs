//! A call of an Apple binding, as Swift calls the operation: each operand evaluated in Rust's
//! order and held, then converted, then the call, then what it gives converted back.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::swift::availability::Since;
use rydshift_ir::host::swift::{
    Access, Completion, Conversion, Detection, Operand, SwiftCall, SwiftOperation,
};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::APPLE;
use super::conversion::Handing;
use super::future::PolledBy;
use crate::body::Lowering;
use crate::swift::{
    Argument, Cast, Expression as SwiftExpression, Statement, Thrown, Throws, Type as SwiftType,
};

impl<'ir> Lowering<'ir, '_> {
    /// The call `call` makes over `arguments`, which gives `expression`'s value. A value the
    /// platform cannot hold panics at `caller`, the call's location.
    pub(crate) fn swift_host_call(
        &mut self,
        call: &'ir SwiftCall,
        proofs: &'ir [Proof],
        caller: Option<CallerLocation>,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        self.module.uses_platform();
        if let Some(module) = &call.module {
            self.module.framework(module, Some(span))?;
        }
        let platform = self.module.context.program.platform;
        if call.availability.on(platform) == Since::Never {
            self.module.error(
                span,
                format!(
                    "rydshift: this binding is not on {}, which the build is for",
                    platform.described()
                ),
            );
            return None;
        }
        let Some(caller) = caller else {
            self.module.error(
                span,
                "rydshift: a binding's call without its caller location",
            );
            return None;
        };
        let location = self.caller_location(caller, span)?;
        let values = self.operands(arguments.iter(), out)?;
        // Every operand is held before any is converted, so a conversion that panics does so
        // once all of them are evaluated, as Rust evaluates them before the binding runs.
        let mut held = Vec::new();
        for (value, operand) in values.into_iter().zip(&call.operands) {
            held.push(match operand {
                // A proof is handed to nothing: it is evaluated only for what evaluating it does.
                Operand::Token => {
                    if !self.settled(&value) {
                        out.push(Statement::Assign {
                            target: SwiftExpression::name("_"),
                            value,
                        });
                    } else if let SwiftExpression::Name(name) = &value {
                        discard_spilled(name, out);
                    }
                    SwiftExpression::Tuple(Vec::new())
                }
                Operand::Receiver(_) | Operand::Argument { .. } | Operand::Conformer
                    if self.settled(&value) =>
                {
                    value
                }
                Operand::Receiver(_) | Operand::Argument { .. } | Operand::Conformer => {
                    self.spill(value, out)
                }
            });
        }
        let mut receiver = None;
        let mut conformer = None;
        let mut handed = Vec::new();
        // The closures the platform calls only during the call, dropped once it ends.
        let mut during = Vec::new();
        for ((operand, value), argument) in call.operands.iter().zip(held).zip(arguments) {
            match operand {
                Operand::Token => {}
                Operand::Conformer => conformer = Some(value),
                Operand::Receiver(conversion) => {
                    let value = self.platform_operand(
                        conversion,
                        value,
                        &argument.ty,
                        proofs,
                        Handing::Call(&location),
                        span,
                        out,
                    )?;
                    // A structure written through `&mut` is the place the reference reaches.
                    receiver = Some(match &argument.ty {
                        Type::Reference { mutable: true, .. } => value.member("value"),
                        _ => value,
                    });
                }
                // A closure is handed as the platform's closure literal, which takes its type
                // from where it is handed.
                Operand::Argument {
                    label,
                    conversion: callback @ Conversion::Callback { .. },
                } => {
                    let (value, dropped) =
                        self.callback_argument(callback, value, &argument.ty, proofs, span, out)?;
                    during.extend(dropped);
                    handed.push(Argument {
                        label: label.clone(),
                        value,
                    });
                }
                // Content a builder takes is handed made, as a closure that gives it.
                Operand::Argument {
                    label,
                    conversion: Conversion::Built(builder),
                } => {
                    let built = self.built_value(value, &argument.ty, builder, span, out)?;
                    let made = if self.settled(&built) {
                        built
                    } else {
                        self.spill(built, out)
                    };
                    handed.push(Argument {
                        label: label.clone(),
                        value: SwiftExpression::Closure {
                            params: Vec::new(),
                            throws: None,
                            output: self.module.built_type(&argument.ty, builder, Some(span))?,
                            body: vec![Statement::Return(Some(made))],
                        }
                        .contextual(),
                    });
                }
                // A future is handed as the runtime's future of it.
                Operand::Argument {
                    label,
                    conversion: Conversion::Future,
                } => {
                    let value = self.future_argument(
                        value,
                        &argument.ty,
                        proofs,
                        PolledBy::Platform,
                        span,
                    )?;
                    handed.push(Argument {
                        label: label.clone(),
                        value,
                    });
                }
                Operand::Argument { label, conversion } => {
                    let value = self.platform_operand(
                        conversion,
                        value,
                        &argument.ty,
                        proofs,
                        Handing::Call(&location),
                        span,
                        out,
                    )?;
                    let value = if self.settled(&value) {
                        value
                    } else {
                        self.spill(value, out)
                    };
                    handed.push(Argument {
                        label: label.clone(),
                        value,
                    });
                }
            }
        }
        let lowered = match &call.operation {
            SwiftOperation::Initializer(owner) => Lowered::Value(
                SwiftExpression::TypeName(self.module.framework_type(owner, Some(span))?)
                    .call_with(handed),
            ),
            SwiftOperation::Method(name) => Lowered::Value(
                self.received(receiver.clone(), span)?
                    .member(name)
                    .call_with(handed),
            ),
            SwiftOperation::StaticMethod { owner, name } => Lowered::Value(
                SwiftExpression::TypeName(self.module.framework_type(owner, Some(span))?)
                    .member(name)
                    .call_with(handed),
            ),
            SwiftOperation::ConformerStatic(name) => {
                let ExpressionKind::Call { call: invoked, .. } = &expression.kind else {
                    self.module
                        .error(span, "rydshift: a binding's operation outside its call");
                    return None;
                };
                let Some(conformer) = invoked.type_arguments.first() else {
                    self.module.error(
                        span,
                        "rydshift: a static method of a protocol called of no conformer",
                    );
                    return None;
                };
                Lowered::Value(
                    SwiftExpression::TypeName(self.ty(conformer, span)?)
                        .member(name)
                        .call_with(handed),
                )
            }
            SwiftOperation::Function { module, name } => {
                self.module.framework(module, Some(span))?;
                Lowered::Value(SwiftExpression::name(module).member(name).call_with(handed))
            }
            SwiftOperation::Property { name, access } => {
                let place = self.received(receiver.clone(), span)?.member(name);
                match access {
                    Access::Get => Lowered::Value(place),
                    Access::Set => self.written(place, handed, span)?,
                }
            }
            SwiftOperation::StaticProperty {
                owner,
                name,
                access,
            } => {
                let place =
                    SwiftExpression::TypeName(self.module.framework_type(owner, Some(span))?)
                        .member(name);
                match access {
                    Access::Get => Lowered::Value(place),
                    Access::Set => self.written(place, handed, span)?,
                }
            }
            SwiftOperation::Subscript(access) => {
                let mut indexes = handed;
                let written = match access {
                    Access::Get => None,
                    Access::Set => indexes.pop(),
                };
                let place = SwiftExpression::Indexed {
                    base: Box::new(self.received(receiver.clone(), span)?),
                    arguments: indexes,
                };
                match access {
                    Access::Get => Lowered::Value(place),
                    Access::Set => self.written(place, written.into_iter().collect(), span)?,
                }
            }
            SwiftOperation::Upcast(path) => Lowered::Value(SwiftExpression::Cast {
                value: Box::new(self.received(receiver.clone(), span)?),
                ty: self.module.framework_type(path, Some(span))?,
                cast: Cast::Up,
            }),
            SwiftOperation::Downcast(path) => Lowered::Value(SwiftExpression::Cast {
                value: Box::new(self.received(receiver.clone(), span)?),
                ty: self.module.framework_type(path, Some(span))?,
                cast: Cast::Down,
            }),
            SwiftOperation::Identical => {
                let other = handed.pop().map(|argument| argument.value);
                let Some(other) = other else {
                    self.module
                        .error(span, "rydshift: a comparison of handles was handed one");
                    return None;
                };
                Lowered::Value(SwiftExpression::Binary {
                    operator: "===",
                    lhs: Box::new(self.received(receiver.clone(), span)?),
                    rhs: Box::new(other),
                })
            }
            SwiftOperation::Identity => Lowered::Value(self.received(receiver.clone(), span)?),
            SwiftOperation::Detect(Detection::Available(proved)) => {
                return Some(self.detected(*proved, out));
            }
            SwiftOperation::Detect(Detection::Platform) => Lowered::Value(
                SwiftExpression::TypeName(SwiftType::named(APPLE, &["Platform"]))
                    .member("detect")
                    .call(Vec::new()),
            ),
            // The witness the call's proof selects makes the adapter its impl has.
            SwiftOperation::Adapt(_) => {
                let (Some(proof), Some(value)) = (proofs.first(), conformer) else {
                    self.module.error(
                        span,
                        "rydshift: an adapter's binding without its value and the proof of its impl",
                    );
                    return None;
                };
                Lowered::Value(
                    SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                        .member(super::ADAPT)
                        .call(vec![value]),
                )
            }
            SwiftOperation::Detect(Detection::MainThread) => Lowered::Value(
                SwiftExpression::TypeName(SwiftType::named(APPLE, &["MainThread"]))
                    .member("detect")
                    .call(Vec::new()),
            ),
        };
        let given = match call.completion {
            Completion::Returned => {
                self.given_where_available(lowered, call, &expression.ty, span, out)?
            }
            Completion::Awaited => self.awaiting(lowered, call, &expression.ty, span)?,
        };
        self.dropped_after(given, during, &expression.ty, span, out)
    }

    /// The value an operation is on, which the resolver hands every operation on one.
    fn received(&self, receiver: Option<SwiftExpression>, span: SpanId) -> Option<SwiftExpression> {
        if receiver.is_none() {
            self.module
                .error(span, "rydshift: an operation on a value was handed none");
        }
        receiver
    }

    /// A write of the one value in `written` to `place`.
    fn written(
        &self,
        place: SwiftExpression,
        mut written: Vec<Argument>,
        span: SpanId,
    ) -> Option<Lowered> {
        let Some(value) = written.pop() else {
            self.module
                .error(span, "rydshift: a write was handed nothing to write");
            return None;
        };
        Some(Lowered::Written {
            place,
            value: value.value,
        })
    }

    /// What `lowered` gives, as the Rust type `ty`: a write gives `()`.
    pub(super) fn finished(
        &mut self,
        lowered: Lowered,
        call: &SwiftCall,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match lowered {
            Lowered::Value(called) => self.given(call, called, ty, span, out),
            Lowered::Written { place, value } => {
                out.push(Statement::Assign {
                    target: place,
                    value,
                });
                Some(SwiftExpression::Tuple(Vec::new()))
            }
        }
    }

    /// What `called` gives, as the Rust type `ty`: `()` once it is called for what it does,
    /// and a `Result` of what a call that throws gives or throws. A call Swift awaits is awaited
    /// where it is made.
    fn given(
        &mut self,
        call: &SwiftCall,
        called: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let output = &call.output;
        let called = match call.completion {
            Completion::Returned => called,
            Completion::Awaited => SwiftExpression::Await(Box::new(called)),
        };
        match output {
            Conversion::Unit => {
                out.push(Statement::Expression(called));
                Some(SwiftExpression::Tuple(Vec::new()))
            }
            Conversion::Throws(value) => {
                let Type::Std(_, parts) = ty else {
                    self.module
                        .error(span, "rydshift: a binding that throws gives no `Result`");
                    return None;
                };
                let value_type = parts.first()?;
                let platform = self.platform_type(value, value_type, span)?;
                let rust = self.ty(value_type, span)?;
                let thrown = Some(Throws {
                    ty: SwiftType::Existential(Box::new(SwiftType::named("Swift", &["Error"]))),
                    thrown: Thrown::Platform,
                });
                let body = vec![Statement::Return(Some(called.tried_as(Thrown::Platform)))];
                let attempt = match call.completion {
                    Completion::Returned => SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: thrown,
                        output: platform.clone(),
                        body,
                    },
                    Completion::Awaited => SwiftExpression::Asynchronous {
                        throws: thrown,
                        output: platform.clone(),
                        body,
                    },
                };
                let name = self.fresh("given");
                let converted =
                    self.rust_value(value, SwiftExpression::Name(name.clone()), value_type, span)?;
                let convert = SwiftExpression::Closure {
                    params: vec![(name, platform)],
                    throws: Some(crate::runtime::thrown::panics()),
                    output: rust,
                    body: vec![Statement::Return(Some(converted))],
                };
                let result = SwiftExpression::TypeName(SwiftType::named(APPLE, &["Bridge"]))
                    .member("result")
                    .call(vec![attempt, convert]);
                Some(match call.completion {
                    Completion::Returned => result.tried(),
                    Completion::Awaited => SwiftExpression::Await(Box::new(result)).tried(),
                })
            }
            Conversion::Same
            | Conversion::Conformer { .. }
            | Conversion::Char
            | Conversion::Count
            | Conversion::Text
            | Conversion::Measure
            | Conversion::Optional(_)
            | Conversion::Sequence(_)
            | Conversion::Data
            | Conversion::Raw { .. }
            | Conversion::Cases { .. }
            | Conversion::Callback { .. }
            | Conversion::Built(_)
            | Conversion::Future
            | Conversion::MainBound(_) => self.rust_value(output, called, ty, span),
            // What a record's members or a tuple's parts are read of is the call's value, made
            // once.
            Conversion::Record { .. } | Conversion::Tuple(_) => {
                let platform = self.platform_type(output, ty, span)?;
                let name = self.fresh("given");
                out.push(Statement::Let {
                    name: name.clone(),
                    ty: Some(platform),
                    value: Some(called),
                });
                self.rust_value(output, SwiftExpression::Name(name), ty, span)
            }
        }
    }
}

/// What an operation is, before what it gives is converted: a value of Swift's, or a write.
pub(super) enum Lowered {
    Value(SwiftExpression),
    Written {
        place: SwiftExpression,
        value: SwiftExpression,
    },
}

/// Makes the constant an earlier operand was held in, where it is `name` and was held among `out`,
/// a discard: a proof is handed to nothing, and Swift warns of a constant never read.
fn discard_spilled(name: &str, out: &mut [Statement]) {
    let held = out.iter_mut().rev().find(
        |statement| matches!(statement, Statement::Let { name: bound, ty: None, value: Some(_) } if bound == name),
    );
    if let Some(statement) = held
        && let Statement::Let {
            value: Some(value), ..
        } = statement
    {
        *statement = Statement::Assign {
            target: SwiftExpression::name("_"),
            value: value.clone(),
        };
    }
}
