//! Calls of callable values.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::{CallReceiver, Expression};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::javascript::ReferenceField;

impl<'a> TsCodegen<'_, 'a> {
    /// A call of a callable value. One that consumes a closure which owns captured values
    /// drops what the closure still holds when the call ends, however it ends.
    pub(crate) fn call_value(
        &self,
        callee: &Expression,
        arguments: &[Expression],
        receiver: CallReceiver,
        callers: (Option<CallerLocation>, Option<CallerLocation>),
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let outer = self.lent_restores.take();
        let called = self.called_value(callee, arguments, receiver, callers, output, span);
        let restores = self.lent_restores.replace(outer);
        let called = self.restored_after(called, restores, output);
        // Generic code may have made the callable.
        self.given_by_generic(called, None, output, span)
    }

    fn called_value(
        &self,
        callee: &Expression,
        arguments: &[Expression],
        receiver: CallReceiver,
        callers: (Option<CallerLocation>, Option<CallerLocation>),
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let called = self.compile_expr(callee);
        // A mutable reference to a callable type parameter can be either the callable object
        // itself or a `Ref` when the caller's place must be replaceable, and one to any other
        // boxed place is its `Ref`. Read through it before invoking it so a preceding
        // `*function = other` is observed.
        let called = match &callee.ty {
            ty if self.generic_reference(ty) => {
                js.call(self.runtime(RuntimeValue::Deref), [called])
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if self.reference_is_boxed(pointee) => {
                js.member(called, ReferenceField::Value.as_str())
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => called,
        };
        // An object whose trait has a function supertrait is called as the function it holds,
        // and dropped, where the call consumes it, as the object.
        let function = |object: JsExpression<'a>| {
            if self.callable_object(&callee.ty) {
                self.object_function(object)
            } else {
                object
            }
        };
        let arguments: Vec<&Expression> = arguments.iter().collect();
        let operands = || -> Vec<JsExpression<'a>> {
            self.operands(&arguments)
                .into_iter()
                .zip(&arguments)
                .map(|(value, argument)| self.lent_references(value, None, &argument.ty, span))
                .collect()
        };
        // What may be a `#[track_caller]` closure is handed the locations the driver gives.
        let located = |mut values: Vec<JsExpression<'a>>| {
            if callers.0.is_some() {
                values.extend(self.handed_caller(callers.0, span));
                values.extend(self.handed_caller(callers.1, span));
            }
            values
        };
        if receiver == CallReceiver::Borrowed || !self.needs_drop(&callee.ty) {
            return js.call(function(called), located(operands()));
        }
        let name = self.spill("once", called, &callee.ty);
        let values = located(operands());
        let call = js.call(function(js.ident(&name)), values);
        let finalizer: Vec<_> = self
            .drop_call(&callee.ty, js.ident(&name))
            .into_iter()
            .collect();
        if matches!(output, Type::Unit | Type::Never) {
            self.push(self.cleanup(vec![js.expr_stmt(call)], finalizer));
            return js.undefined();
        }
        let slot = self.temp("v");
        self.push(js.let_decl(&slot, Some(self.compile_type(output)), None, false));
        let store = js.expr_stmt(js.assign(js.target_ident(&slot), call));
        self.push(self.cleanup(vec![store], finalizer));
        js.ident(&slot)
    }
}
