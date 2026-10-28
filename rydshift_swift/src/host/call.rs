//! A call of an Apple binding, as Swift calls the operation: each operand evaluated in Rust's
//! order and held, then converted, then the call, then what it gives converted back.

use rydshift_ir::expression::Expression;
use rydshift_ir::host::swift::{
    Access, Conversion, Detection, Isolation, Operand, SwiftCall, SwiftOperation,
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
                    }
                    SwiftExpression::Tuple(Vec::new())
                }
                Operand::Receiver(_) | Operand::Argument { .. } if self.settled(&value) => value,
                Operand::Receiver(_) | Operand::Argument { .. } => self.spill(value, out),
            });
        }
        let mut receiver = None;
        let mut handed = Vec::new();
        for ((operand, value), argument) in call.operands.iter().zip(held).zip(arguments) {
            match operand {
                Operand::Token => {}
                Operand::Receiver(conversion) => {
                    let value = self.platform_value(conversion, value, &argument.ty, span)?;
                    // A structure written through `&mut` is the place the reference reaches.
                    receiver = Some(match &argument.ty {
                        Type::Reference { mutable: true, .. } => value.member("value"),
                        _ => value,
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
        let called = match &call.operation {
            SwiftOperation::Initializer(owner) => {
                SwiftExpression::TypeName(self.module.framework_type(owner, Some(span))?)
                    .call_with(handed)
            }
            SwiftOperation::Method(name) => self
                .received(receiver.clone(), span)?
                .member(name)
                .call_with(handed),
            SwiftOperation::StaticMethod { owner, name } => {
                SwiftExpression::TypeName(self.module.framework_type(owner, Some(span))?)
                    .member(name)
                    .call_with(handed)
            }
            SwiftOperation::Function { module, name } => {
                self.module.framework(module, Some(span))?;
                SwiftExpression::name(module).member(name).call_with(handed)
            }
            SwiftOperation::Property { name, access } => {
                let place = self.received(receiver.clone(), span)?.member(name);
                match access {
                    Access::Get => place,
                    Access::Set => return self.written(place, handed, span, out),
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
                    Access::Get => place,
                    Access::Set => return self.written(place, handed, span, out),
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
                    Access::Get => place,
                    Access::Set => {
                        return self.written(place, written.into_iter().collect(), span, out);
                    }
                }
            }
            SwiftOperation::Upcast(path) => SwiftExpression::Cast {
                value: Box::new(self.received(receiver.clone(), span)?),
                ty: self.module.framework_type(path, Some(span))?,
                cast: Cast::Up,
            },
            SwiftOperation::Downcast(path) => SwiftExpression::Cast {
                value: Box::new(self.received(receiver.clone(), span)?),
                ty: self.module.framework_type(path, Some(span))?,
                cast: Cast::Down,
            },
            SwiftOperation::Identical => {
                let other = handed.pop().map(|argument| argument.value);
                let Some(other) = other else {
                    self.module
                        .error(span, "rydshift: a comparison of handles was handed one");
                    return None;
                };
                SwiftExpression::Binary {
                    operator: "===",
                    lhs: Box::new(self.received(receiver.clone(), span)?),
                    rhs: Box::new(other),
                }
            }
            SwiftOperation::Identity => self.received(receiver.clone(), span)?,
            SwiftOperation::Detect(detection) => {
                let proof = match detection {
                    Detection::Platform => "Platform",
                    Detection::MainThread => "MainThread",
                };
                SwiftExpression::TypeName(SwiftType::named(APPLE, &[proof]))
                    .member("detect")
                    .call(Vec::new())
            }
        };
        self.given(&call.output, called, &expression.ty, span, out)
    }

    /// The value an operation is on, which the resolver hands every operation on one.
    fn received(&self, receiver: Option<SwiftExpression>, span: SpanId) -> Option<SwiftExpression> {
        if receiver.is_none() {
            self.module
                .error(span, "rydshift: an operation on a value was handed none");
        }
        receiver
    }

    /// A write of the one value in `written` to `place`, which gives `()`.
    fn written(
        &mut self,
        place: SwiftExpression,
        mut written: Vec<Argument>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(value) = written.pop() else {
            self.module
                .error(span, "rydshift: a write was handed nothing to write");
            return None;
        };
        out.push(Statement::Assign {
            target: place,
            value: value.value,
        });
        Some(SwiftExpression::Tuple(Vec::new()))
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
            | Conversion::Record { .. } => self.rust_value(output, called, ty, span),
        }
    }
}
