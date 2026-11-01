//! `std::panic`'s catching, unwinding and hook: the runtime's, which carries each panic's payload
//! as Rust's does, and runs the hook on the thread that panicked as the panic begins.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::symbol::SpanId;

use super::proof_of;
use crate::body::Lowering;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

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

    /// `panic_any(value)`: a panic whose payload is the value, told apart by the identity of its
    /// type, which the call proves `Any` of. One with glue would be dropped by whoever takes the
    /// payload, which a `DynAny` of a value that owns nothing does not do.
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
        if self.module.has_glue(&proof.trait_ref.self_ty, span)? {
            return self
                .module
                .unsupported(Some(span), "`panic_any` of a value with a destructor");
        }
        let identity = self.witness(proof, span)?.member("typeId").call(Vec::new());
        let value = self.one(arguments, span, out)?;
        let payload = Runtime::DynAny.value().call_with(vec![
            Argument::unlabelled(identity),
            Argument {
                label: Some("shared".to_owned()),
                value,
            },
            Argument::unlabelled(SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panic_type()),
                output: SwiftType::unit(),
                body: Vec::new(),
            }),
        ]);
        Some(
            Runtime::Panics
                .value()
                .member("panicAny")
                .call(vec![payload])
                .tried(),
        )
    }
}
