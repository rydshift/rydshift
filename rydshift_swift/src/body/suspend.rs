//! An async block, and an `async fn`'s body: the runtime's future of it, stepped by the steps the
//! body is split into at each suspension, the first of which the first poll runs; and `yield`, the
//! suspension, which gives the context the poll after it hands the body.

use rydshift_ir::expression::{Capture, Expression};
use rydshift_ir::item::Param;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::resume::{Machine, suspends_in};
use super::{Dest, Lowering};
use crate::runtime::{Runtime, panic_type};
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};

impl<'ir> Lowering<'ir, '_> {
    /// An async block of `ty`, a future, whose body takes the context of the poll that runs it
    /// as `params`' one, and which takes `captures` by value, dropped once the body ends,
    /// however it ends, or with the future where it is dropped before it is first polled.
    pub(crate) fn coroutine(
        &mut self,
        params: &'ir [Param],
        body: &'ir Expression,
        captures: &'ir [Capture],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Std(StdType::Future, arguments) = ty else {
            self.module.error(
                span,
                "rydshift: an async block of a type that is no future's",
            );
            return None;
        };
        let (Some(output), [context]) = (arguments.first(), params) else {
            self.module.error(
                span,
                "rydshift: an async block of other than one output and the context it is polled with",
            );
            return None;
        };
        let taken = self.take(captures, span, out)?;
        let ended = Runtime::StepEnd.ty(vec![self.ty(output, span)?]);
        let step = self.fresh("step");
        let machine = Machine {
            step: step.clone(),
            ended: ended.clone(),
            span,
        };
        let started = self.inside(&taken, true, |lowering| {
            lowering.async_body(context, body, &machine)
        })?;
        let step_type = SwiftType::Function {
            params: vec![Runtime::Resumption.ty(Vec::new())],
            throws: Some(Box::new(panic_type())),
            output: Box::new(ended.clone()),
        };
        // The step is read by the closure it is first set to, as it sets the next.
        out.push(Statement::Var {
            name: step.clone(),
            ty: Some(SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![step_type],
            }),
            value: Some(SwiftExpression::Literal(Literal::Nil)),
        });
        out.push(Statement::Assign {
            target: SwiftExpression::name(&step),
            value: SwiftExpression::Closure {
                params: vec![("resumed".to_owned(), Runtime::Resumption.ty(Vec::new()))],
                throws: Some(panic_type()),
                output: ended.clone(),
                body: started,
            },
        });
        let future = Runtime::Future.ty(vec![self.ty(output, span)?]);
        Some(
            SwiftExpression::TypeName(future)
                .member("stepping")
                .call_with(vec![
                    Argument {
                        label: Some("owned".to_owned()),
                        value: self.owned_drop(&taken, span)?,
                    },
                    Argument {
                        label: None,
                        value: SwiftExpression::Closure {
                            params: vec![(
                                "resumed".to_owned(),
                                Runtime::Resumption.ty(Vec::new()),
                            )],
                            throws: Some(panic_type()),
                            output: ended,
                            body: vec![Statement::Return(Some(
                                SwiftExpression::Forced(Box::new(SwiftExpression::name(&step)))
                                    .call(vec![SwiftExpression::name("resumed")])
                                    .tried(),
                            ))],
                        },
                    },
                ]),
        )
    }

    /// What the first step of an async body runs: the context the poll hands it bound to the
    /// body's parameter, then the body, split at each suspension.
    fn async_body(
        &mut self,
        context: &'ir Param,
        body: &'ir Expression,
        machine: &Machine,
    ) -> Option<Vec<Statement>> {
        let (name, bound) = self.param_binding(context)?;
        let owned = vec![(context.local, self.local(context.local, context.span)?)];
        let mut lowered = bound;
        // What follows its value never runs: it returns, or never ends.
        let _ = self.owning(owned, machine.span, &mut lowered, |lowering, inner| {
            lowering.lower_into(body, &Dest::Return, inner)
        });
        let polled = SwiftExpression::name("resumed")
            .member("polled")
            .call(Vec::new())
            .tried();
        // The context is the poll's, which each suspension sets again; a body that never suspends
        // never reads it.
        let mut statements = vec![if suspends_in(&lowered) {
            Statement::Var {
                name,
                ty: Some(self.ty(&context.ty, context.span)?),
                value: Some(polled),
            }
        } else {
            Statement::Assign {
                target: SwiftExpression::name("_"),
                value: polled,
            }
        }];
        statements.extend(lowered);
        self.resumable_body(statements, machine)
    }

    /// `yield value`: where the async body suspends until the next poll, which gives the context
    /// that poll hands it.
    pub(crate) fn suspended(
        &mut self,
        value: &'ir Expression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !self.suspending {
            return self
                .module
                .unsupported(Some(span), "a `yield` outside an async body");
        }
        self.lower_into(value, &Dest::Discard, out)?;
        let into = self.fresh("polled");
        out.push(Statement::Var {
            name: into.clone(),
            ty: Some(self.ty(ty, span)?),
            value: None,
        });
        out.push(Statement::Suspend { into: into.clone() });
        Some(SwiftExpression::Name(into))
    }
}
