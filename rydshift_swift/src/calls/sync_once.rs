//! `sync::Once` and the `OnceState` its `call_once_force` lends (`sync/Once.swift`): made by the
//! runtime's `Once`, asked by its methods. A closure it runs is a maker the runtime drops uncalled
//! where the `Once` has completed or refuses it, as Rust drops it.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::sync_once::SyncOnceFunction;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::runtime::{Concurrency, MODULE, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn sync_once_call(
        &mut self,
        function: SyncOnceFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if function == SyncOnceFunction::New {
            return Some(
                Runtime::Concurrency(Concurrency::Once)
                    .value()
                    .call(Vec::new()),
            );
        }
        let mut values = self.own_caller(|lowering| lowering.operands(arguments.iter(), out))?;
        if function.takes_closure() {
            let maker = match function {
                SyncOnceFunction::CallOnceForce => "OnceForceMaker",
                SyncOnceFunction::New
                | SyncOnceFunction::CallOnce
                | SyncOnceFunction::IsCompleted
                | SyncOnceFunction::Wait
                | SyncOnceFunction::WaitForce
                | SyncOnceFunction::StateIsPoisoned => "CellMaker",
            };
            let (Some(closure), Some(argument)) = (values.get(1).cloned(), arguments.get(1)) else {
                self.module
                    .error(span, "rydshift: a call of a `Once` without its closure");
                return None;
            };
            let held = self.closure_held(closure, &argument.ty, span, out)?;
            let made = SwiftExpression::TypeName(SwiftType::Named {
                path: vec![MODULE.to_owned(), maker.to_owned()],
                arguments: Vec::new(),
            })
            .call(vec![held]);
            if let Some(slot) = values.get_mut(1) {
                *slot = made;
            }
        }
        let (name, tried) = match function {
            SyncOnceFunction::New => ("init", false),
            SyncOnceFunction::CallOnce => ("callOnce", true),
            SyncOnceFunction::CallOnceForce => ("callOnceForce", true),
            SyncOnceFunction::IsCompleted => ("isCompleted", false),
            SyncOnceFunction::Wait => ("wait", true),
            SyncOnceFunction::WaitForce => ("waitForce", false),
            SyncOnceFunction::StateIsPoisoned => ("isPoisoned", false),
        };
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module
                .error(span, "rydshift: a call of a `Once` without the `Once`");
            return None;
        };
        let made = receiver.member(name).call(values.collect());
        let made = if tried { made.tried() } else { made };
        self.caller_handed(made, call, span)
    }
}
