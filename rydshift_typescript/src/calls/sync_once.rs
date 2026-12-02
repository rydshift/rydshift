//! `Once` (`SyncOnceFunction`), each a function of the runtime's `Once` namespace, and
//! `OnceState::is_poisoned` of its `OnceState`. A closure is handed with the glue that drops it,
//! which the runtime calls where the `Once` has no use for the closure; `call_once` is handed
//! where it is called before it, as a poisoned `Once` panics there.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::sync_once::SyncOnceFunction;
use rydshift_ir::symbol::{CallerLocation, SpanId};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// `function` handed `values`, the location of the call where it tracks its caller.
    pub(crate) fn sync_once_call(
        &self,
        function: SyncOnceFunction,
        arguments: &[&Expression],
        caller: Option<CallerLocation>,
        mut values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (namespace, member) = match function {
            SyncOnceFunction::New => (RuntimeValue::Once, "new"),
            SyncOnceFunction::CallOnce => (RuntimeValue::Once, "callOnce"),
            SyncOnceFunction::CallOnceForce => (RuntimeValue::Once, "callOnceForce"),
            SyncOnceFunction::IsCompleted => (RuntimeValue::Once, "isCompleted"),
            SyncOnceFunction::Wait => (RuntimeValue::Once, "wait"),
            SyncOnceFunction::WaitForce => (RuntimeValue::Once, "waitForce"),
            SyncOnceFunction::StateIsPoisoned => (RuntimeValue::OnceState, "isPoisoned"),
        };
        if function.takes_closure() {
            let glue = arguments
                .get(1)
                .and_then(|closure| self.drop_function(&closure.ty));
            // `call_once_force` has no location to hand: its glue follows its closure.
            let trailing = match function {
                SyncOnceFunction::CallOnce => vec![self.handed_caller(caller, span), glue],
                SyncOnceFunction::New
                | SyncOnceFunction::CallOnceForce
                | SyncOnceFunction::IsCompleted
                | SyncOnceFunction::Wait
                | SyncOnceFunction::WaitForce
                | SyncOnceFunction::StateIsPoisoned => vec![glue],
            };
            values.extend(self.trailing_optional(trailing));
        }
        self.js.call(self.runtime_member(namespace, member), values)
    }
}
