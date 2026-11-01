//! `std::panic`'s catching, unwinding and hook: the runtime's, which carries each panic's payload
//! as Rust's does, and runs the hook on the thread that panicked as the panic begins.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::symbol::SpanId;

use super::proof_of;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn unwind_call(
        &mut self,
        function: UnwindFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // What each function of one value makes of it.
        let lowered: fn(SwiftExpression) -> SwiftExpression = match function {
            // Where a panic began is not known to the generated code.
            UnwindFunction::HookInfoLocation
            | UnwindFunction::LocationCaller
            | UnwindFunction::LocationFile
            | UnwindFunction::LocationLine
            | UnwindFunction::LocationColumn => {
                return self
                    .module
                    .unsupported(Some(span), "the location of a panic");
            }
            UnwindFunction::TakeHook => {
                return Some(
                    Runtime::Panics
                        .value()
                        .member("takeHook")
                        .call(Vec::new())
                        .tried(),
                );
            }
            UnwindFunction::PanicAny => return self.panic_any(call, arguments, span, out),
            UnwindFunction::CatchUnwind => |value| {
                Runtime::Panics
                    .value()
                    .member("catchUnwind")
                    .call(vec![value])
            },
            UnwindFunction::ResumeUnwind => |value| {
                Runtime::Panics
                    .value()
                    .member("resumeUnwind")
                    .call(vec![value])
                    .tried()
            },
            UnwindFunction::SetHook => |value| {
                Runtime::Panics
                    .value()
                    .member("setHook")
                    .call(vec![value])
                    .tried()
            },
            UnwindFunction::HookInfoPayload => |value| value.member("payload"),
            UnwindFunction::HookInfoPayloadAsStr => |value| value.member("payloadAsStr"),
        };
        let value = self.one(arguments, span, out)?;
        Some(lowered(value))
    }

    /// `panic_any(value)`: a panic whose payload is a `Box<dyn Any>` that owns the value, told
    /// apart by the identity of its type, which the call proves `Any` of.
    fn panic_any(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = proof_of(&call.proofs, StdTrait::Any) else {
            self.module.error(
                span,
                "rydshift: a `panic_any` without the `Any` of its payload",
            );
            return None;
        };
        let value = self.one(arguments, span, out)?;
        let payload = self.owned_any(proof, value, span, out)?;
        Some(
            Runtime::Panics
                .value()
                .member("panicAny")
                .call(vec![payload])
                .tried(),
        )
    }
}
