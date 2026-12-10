//! The atomics held by translated code, which only the program's one thread reaches.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::atomic::{AtomicFunction, AtomicMethod};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::atomic::AtomicMember;
use super::super::runtime::{RuntimeValue, RuntimeValue as Value};

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn atomic_call(
        &self,
        function: AtomicFunction,
        arguments: &[&Expression],
        mut values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let (namespace, member) = match function {
            AtomicFunction::Fence => (RuntimeValue::AtomicOrdering, AtomicMember::Fence),
            AtomicFunction::CompilerFence => {
                (RuntimeValue::AtomicOrdering, AtomicMember::CompilerFence)
            }
            AtomicFunction::Method(method) => (RuntimeValue::Atomic, AtomicMember::of(method)),
        };
        if matches!(function, AtomicFunction::Method(AtomicMethod::New))
            && let Some(Type::Int(integer)) = arguments.first().map(|argument| &argument.ty)
        {
            values.push(self.runtime(Value::of_int(*integer, self.program.integers)));
        }
        let new = matches!(function, AtomicFunction::Method(AtomicMethod::New));
        let member = if new
            && arguments
                .first()
                .is_some_and(|argument| argument.ty == Type::Bool)
        {
            AtomicMember::NewBool
        } else if new
            && let Some(Expression {
                ty: Type::RawPointer { pointee, .. },
                span,
                ..
            }) = arguments.first()
        {
            // Its compare-exchange compares the objects pointers are, which is their addresses.
            if self.addressed(pointee, *span).is_none() {
                return self.js.undefined();
            }
            AtomicMember::NewPtr
        } else {
            member
        };
        self.js
            .call(self.runtime_member(namespace, member.as_str()), values)
    }
}
