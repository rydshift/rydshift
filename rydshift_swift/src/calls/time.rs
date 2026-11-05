//! Spans and points of time: the runtime's `RustDuration`, `Instant` and `SystemTime`, made by
//! their statics and asked by their methods.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::duration::DurationFunction;
use rydshift_ir::symbol::SpanId;

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn duration_call(
        &mut self,
        function: DurationFunction,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let called = match function {
            DurationFunction::FromSecs => Called::Made(Runtime::RustDuration, "fromSecs"),
            DurationFunction::FromMillis => Called::Made(Runtime::RustDuration, "fromMillis"),
            DurationFunction::AsSecs => Called::Method("asSecs"),
            DurationFunction::SubsecMillis => Called::Method("subsecMillis"),
            DurationFunction::AsMillis => Called::Method("asMillis"),
        };
        self.runtime_call(called, Panics::Never, arguments, span, out)
    }
}
