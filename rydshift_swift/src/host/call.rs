//! A call of an Apple binding, as Swift calls the operation: each operand evaluated in Rust's
//! order and held, then converted, then the call, then what it gives converted back.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::host::swift::{
    Access, Availability, Conversion, Detection, Isolation, Operand, Since, SwiftCall,
    SwiftOperation,
};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::APPLE;
use crate::body::Lowering;
use crate::decisions;
use crate::swift::{Argument, Cast, Expression as SwiftExpression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// The call `call` makes over `arguments`, which gives `expression`'s value.
    pub(crate) fn swift_host_call(
        &mut self,
        call: &'ir SwiftCall,
        proofs: &'ir [Proof],
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        if call.isolation == Isolation::MainActor
            && self.module.context.program.isolation == decisions::Isolation::Nonisolated
        {
            self.module.error(
                span,
                "rydshift: this binding runs on the main actor: set `isolation = \"main-actor\"` in `[translation]`",
            );
            return None;
        }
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
                    let value = self.platform_value(conversion, value, &argument.ty, span)?;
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
                        self.callback_argument(callback, value, &argument.ty, span, out)?;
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
                        },
                    });
                }
                Operand::Argument { label, conversion } => {
                    let value = self.platform_value(conversion, value, &argument.ty, span)?;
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
        let given = self.given_where_available(lowered, call, expression, span, out)?;
        self.dropped_after(given, during, &expression.ty, span, out)
    }

    /// What `lowered` gives once made: where it is newer than the oldest version the build runs
    /// on, it is made where Swift knows the platform has it, which the binding's token proves.
    fn given_where_available(
        &mut self,
        lowered: Lowered,
        call: &SwiftCall,
        expression: &Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let platform = self.module.context.program.platform;
        let Some(version) = self.module.newer(call.availability) else {
            return self.finished(lowered, &call.output, &expression.ty, span, out);
        };
        let mut then = Vec::new();
        // A call that gives `()` is run for what it does, and nothing carries its value out.
        let given = if expression.ty == Type::Unit {
            self.finished(lowered, &call.output, &expression.ty, span, &mut then)?;
            SwiftExpression::Tuple(Vec::new())
        } else {
            let swift_type = self.named_ty(&expression.ty, span)?;
            let name = self.fresh("available");
            out.push(Statement::Let {
                name: name.clone(),
                ty: Some(swift_type),
                value: None,
            });
            let value = self.finished(lowered, &call.output, &expression.ty, span, &mut then)?;
            then.push(Statement::Assign {
                target: SwiftExpression::name(&name),
                value,
            });
            SwiftExpression::Name(name)
        };
        out.push(Statement::IfAvailable {
            platform: platform.swift_name(),
            version: version.to_string(),
            then,
            otherwise: vec![Statement::Expression(
                SwiftExpression::TypeName(SwiftType::named(APPLE, &["Bridge"]))
                    .member("unavailable")
                    .call(Vec::new()),
            )],
        });
        Some(given)
    }

    /// The token proving what has `proved`, where the platform the program runs on has it.
    fn detected(&mut self, proved: Availability, out: &mut Vec<Statement>) -> SwiftExpression {
        let token = SwiftType::named(APPLE, &["Available"]);
        let optional = SwiftType::Named {
            path: vec!["Swift".to_owned(), "Optional".to_owned()],
            arguments: vec![token.clone()],
        };
        let some = SwiftExpression::TypeName(optional.clone())
            .member("some")
            .call(vec![SwiftExpression::TypeName(token).call(Vec::new())]);
        let none = SwiftExpression::TypeName(optional.clone()).member("none");
        let platform = self.module.context.program.platform;
        if proved.on(platform) == Since::Never {
            return none;
        }
        let Some(version) = self.module.newer(proved) else {
            return some;
        };
        let name = self.fresh("detected");
        out.push(Statement::Let {
            name: name.clone(),
            ty: Some(optional),
            value: None,
        });
        out.push(Statement::IfAvailable {
            platform: platform.swift_name(),
            version: version.to_string(),
            then: vec![Statement::Assign {
                target: SwiftExpression::name(&name),
                value: some,
            }],
            otherwise: vec![Statement::Assign {
                target: SwiftExpression::name(&name),
                value: none,
            }],
        });
        SwiftExpression::Name(name)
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
    fn finished(
        &mut self,
        lowered: Lowered,
        output: &Conversion,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match lowered {
            Lowered::Value(called) => self.given(output, called, ty, span, out),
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
    /// and a `Result` of what a call that throws gives or throws.
    fn given(
        &mut self,
        output: &Conversion,
        called: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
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
                let attempt = SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(SwiftType::Existential(Box::new(SwiftType::named(
                        "Swift",
                        &["Error"],
                    )))),
                    output: platform.clone(),
                    body: vec![Statement::Return(Some(called.tried()))],
                };
                let name = self.fresh("given");
                let converted =
                    self.rust_value(value, SwiftExpression::Name(name.clone()), value_type, span)?;
                let convert = SwiftExpression::Closure {
                    params: vec![(name, platform)],
                    throws: Some(crate::runtime::Runtime::Panic.ty(Vec::new())),
                    output: rust,
                    body: vec![Statement::Return(Some(converted))],
                };
                Some(
                    SwiftExpression::TypeName(SwiftType::named(APPLE, &["Bridge"]))
                        .member("result")
                        .call(vec![attempt, convert])
                        .tried(),
                )
            }
            Conversion::Same
            | Conversion::Count
            | Conversion::Text
            | Conversion::Optional(_)
            | Conversion::Sequence(_)
            | Conversion::Data
            | Conversion::Raw { .. }
            | Conversion::Cases { .. }
            | Conversion::Record { .. }
            | Conversion::Callback { .. }
            | Conversion::Built(_) => self.rust_value(output, called, ty, span),
        }
    }
}

/// What an operation is, before what it gives is converted: a value of Swift's, or a write.
enum Lowered {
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
