//! A call of a value: a closure, a function pointer, a box of a function or a parameter taken
//! as one.

use rydshift_ir::expression::{CallReceiver, Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::Lowering;
use crate::runtime::{Runtime, panics};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::changed_in_place;

impl<'ir> Lowering<'ir, '_> {
    /// A call of the value `callee` is with `arguments`: of what it borrows, where a borrow of
    /// one is called. One that consumes a closure owning a value with glue drops what it still
    /// holds when the call ends, however it ends, as Rust drops what `call_once` was handed.
    pub(crate) fn call_value(
        &mut self,
        expression: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ExpressionKind::CallValue {
            callee,
            arguments,
            receiver,
            caller,
            trait_caller,
        } = &expression.kind
        else {
            self.module.error(
                span,
                "rydshift: a call of a value that is no call of a value",
            );
            return None;
        };
        let output = &expression.ty;
        let receiver = *receiver;
        // A call reads the closure in its place, which a copy of it would not change.
        let borrowed = if let ExpressionKind::Borrow { place, .. } = &callee.kind {
            place.as_ref()
        } else {
            callee
        };
        let called = if let ExpressionKind::Copy { operand, .. } = &borrowed.kind
            && matches!(operand.ty, Type::Function { .. })
        {
            operand.as_ref()
        } else {
            borrowed
        };
        if let Type::Parameter(param) = called.ty.peel_references()
            && !self.module.is_erased(param)
        {
            return self
                .module
                .unsupported(Some(span), "a call of a value of a type parameter");
        }
        let mut values = self
            .operands(std::iter::once(called).chain(arguments), out)?
            .into_iter();
        let Some(function) = values.next() else {
            self.module.error(span, "rydshift: a call of no value");
            return None;
        };
        // A `&mut` of a function is its place.
        let function = if let Type::Reference {
            mutable: true,
            pointee,
        } = &called.ty
            && !changed_in_place(pointee)
        {
            function.member("value")
        } else {
            function
        };
        let function = if let Type::Std(StdType::AssertUnwindSafe, _) = called.ty.peel_references()
        {
            crate::types::asserted(function, called.ty.peel_references())
        } else {
            function
        };
        let mut arguments: Vec<SwiftExpression> = values.collect();
        // A `#[track_caller]` closure is handed where it is called.
        let located = matches!(called.ty.peel_references(), Type::Function { caller, .. } if caller.tracks())
            || matches!(called.ty.peel_references(), Type::Parameter(param) if self.module.is_erased(param));
        if located {
            let Some(caller) = *caller else {
                self.module.error(
                    span,
                    "rydshift: a call of a `#[track_caller]` closure without its caller location",
                );
                return None;
            };
            arguments.push(self.caller_location(caller, span)?);
            let Some(trait_caller) = *trait_caller else {
                self.module.error(
                    span,
                    "rydshift: a tracked callable without its function-trait location",
                );
                return None;
            };
            arguments.push(self.caller_location(trait_caller, span)?);
        } else {
            self.caller_consumed |= caller.is_some();
        }
        // A box of a function is its `Owning`, called as Rust's `impl Fn for Box<F>` calls it,
        // and so is a closure that owns a value with glue, and a parameter taken as one.
        if !self.module.is_owning(called.ty.peel_references()) {
            return Some(function.call(arguments).tried());
        }
        if receiver == CallReceiver::Borrowed {
            return Some(function.member("call").call(arguments).tried());
        }
        let held = self.spill(function, out);
        let call = held.clone().member("call").call(arguments).tried();
        let ty = self.ty(output, span)?;
        Some(
            Runtime::Panics
                .value()
                .member("withCleanup")
                .call(vec![
                    SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: Some(panics()),
                        output: ty,
                        body: vec![Statement::Return(Some(call))],
                    },
                    SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: Some(panics()),
                        output: SwiftType::unit(),
                        body: vec![Statement::Expression(
                            held.member("drop").call(Vec::new()).tried(),
                        )],
                    },
                ])
                .tried(),
        )
    }
}
