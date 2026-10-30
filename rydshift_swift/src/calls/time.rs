//! Spans and points of time: the runtime's `RustDuration`, `Instant` and `SystemTime`, made by
//! their statics and asked by their methods.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::duration::DurationFunction;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

/// How a function of time is called: a static of the runtime's type, or a method of what it is
/// called on, its first argument.
#[derive(Clone, Copy)]
pub(super) enum Timed {
    Made(Runtime, &'static str),
    Method(&'static str),
}

/// Whether a function of time may panic, and is called with `try`.
#[derive(Clone, Copy)]
pub(super) enum Panics {
    May,
    Never,
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn time_call(
        &mut self,
        timed: Timed,
        panics: Panics,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let call = match timed {
            Timed::Made(runtime, name) => runtime.value().member(name).call(values.collect()),
            Timed::Method(name) => {
                let Some(receiver) = values.next() else {
                    self.module
                        .error(span, "rydshift: a method of time without its receiver");
                    return None;
                };
                receiver.member(name).call(values.collect())
            }
        };
        Some(match panics {
            Panics::May => call.tried(),
            Panics::Never => call,
        })
    }

    pub(super) fn duration_call(
        &mut self,
        function: DurationFunction,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let timed = match function {
            DurationFunction::FromSecs => Timed::Made(Runtime::RustDuration, "fromSecs"),
            DurationFunction::FromMillis => Timed::Made(Runtime::RustDuration, "fromMillis"),
            DurationFunction::AsSecs => Timed::Method("asSecs"),
            DurationFunction::SubsecMillis => Timed::Method("subsecMillis"),
            DurationFunction::AsMillis => Timed::Method("asMillis"),
        };
        self.time_call(timed, Panics::Never, arguments, span, out)
    }
}
