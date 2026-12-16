//! A call of a value: a closure, a function pointer, a box of a function or a parameter taken
//! as one.

use rydshift_ir::expression::{CallReceiver, Expression, ExpressionKind};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::super::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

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
        // An object whose trait has a function supertrait is called as the function it holds.
        if self.module.holds_callable(&called.ty, span) {
            let value = self.value(called, out)?;
            let function = self.object_function(value, &called.ty, span)?;
            let function = self.spill(function, out);
            let arguments = self.operands(arguments.iter(), out)?;
            // The function an object holds takes no location: one that tracks its caller was
            // handed the vtable shim's when the object was made.
            self.caller_consumed |= caller.is_some();
            return self.owning_call(function, arguments, receiver, output, span, out);
        }
        if let Type::Parameter(param) = called.ty.peel_references()
            && !self.module.is_erased(param)
        {
            self.module.error(
                span,
                "rydshift: a callable type parameter reached body lowering without being erased",
            );
            return None;
        }
        // A closure in a field of a copy is called in the field of what the copy reads.
        let (function, values) = if let ExpressionKind::Field {
            base,
            symbol,
            variant,
            field,
        } = &called.kind
            && let ExpressionKind::Copy { operand, .. } = &base.kind
        {
            let member = self.field_member(*symbol, *variant, *field, span)?;
            let read = self.value(operand, out)?;
            let held = if self.settled(&read) {
                read
            } else {
                self.spill(read, out)
            };
            (
                held.member(&member),
                self.operands(arguments.iter(), out)?.into_iter(),
            )
        } else if !std::ptr::eq(borrowed, callee.as_ref()) {
            // A callee the call borrows is read where it is, and owns nothing to drop.
            let read = self.value(called, out)?;
            let held = if self.settled(&read) {
                read
            } else {
                self.spill(read, out)
            };
            (held, self.operands(arguments.iter(), out)?.into_iter())
        } else {
            let mut values = self
                .operands(std::iter::once(called).chain(arguments), out)?
                .into_iter();
            let Some(function) = values.next() else {
                self.module.error(span, "rydshift: a call of no value");
                return None;
            };
            (function, values)
        };
        // A `&mut` of a function is its place, and one of another borrow the place of that.
        let mut function = function;
        let mut reached = &called.ty;
        while let Type::Reference { mutable, pointee } = reached {
            if *mutable && !mutable_reference_is_object(pointee) {
                function = function.member("value");
            }
            reached = pointee;
        }
        // A function pointer calls the function it holds beside its address.
        let function = if matches!(
            called.ty.peel_references(),
            Type::Function {
                captures: Captures::Pointer,
                ..
            }
        ) {
            function.member("function")
        } else {
            function
        };
        // An asserted callable is already its `Owning`; calling it must keep ownership attached.
        let mut arguments: Vec<SwiftExpression> = values.collect();
        // A `#[track_caller]` closure is handed where it is called, and so is a parameter taken as
        // a located function, behind a borrow or in a box, as its type says.
        if self.module.takes_locations(&called.ty) {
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
            // A function read out of a place is called as a local: Swift calls no closure stored
            // in a property of a type generic at a parameter pack, as an `Owning`'s is.
            let function = if self.settled(&function) {
                function
            } else {
                self.spill(function, out)
            };
            return Some(function.call(arguments).tried());
        }
        self.owning_call(function, arguments, receiver, output, span, out)
    }

    /// A call of `function`, an `Owning`, with `arguments`: one that consumes it drops what it
    /// still holds when the call ends, however it ends.
    fn owning_call(
        &mut self,
        function: SwiftExpression,
        arguments: Vec<SwiftExpression>,
        receiver: CallReceiver,
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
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
