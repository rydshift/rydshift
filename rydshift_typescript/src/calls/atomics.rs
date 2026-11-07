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
        let member = if matches!(function, AtomicFunction::Method(AtomicMethod::New))
            && arguments
                .first()
                .is_some_and(|argument| argument.ty == Type::Bool)
        {
            AtomicMember::NewBool
        } else {
            member
        };
        self.js
            .call(self.runtime_member(namespace, member.as_str()), values)
    }
}
