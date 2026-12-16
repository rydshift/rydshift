//! `std::panic`'s catching, unwinding and hook: the runtime's, which carries each panic's payload
//! as Rust's does, and runs the hook on the thread that panicked as the panic begins.

use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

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
        if function == UnwindFunction::LocationCaller {
            let Some(caller) = call.caller else {
                self.module.error(
                    span,
                    "rydshift: `Location::caller` without its caller location",
                );
                return None;
            };
            return self.caller_location(caller, span);
        }
        // What each function of one value makes of it.
        let lowered: fn(SwiftExpression) -> SwiftExpression = match function {
            UnwindFunction::HookInfoLocation => |value| value.member("location").call(Vec::new()),
            UnwindFunction::LocationFile => |value| value.member("file").call(Vec::new()),
            UnwindFunction::LocationLine => |value| value.member("line").call(Vec::new()),
            UnwindFunction::LocationColumn => |value| value.member("column").call(Vec::new()),
            UnwindFunction::LocationCaller => {
                self.module.error(
                    span,
                    "rydshift: `Location::caller` reached ordinary unwind lowering",
                );
                return None;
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
        // `catch_unwind` calls what it is handed. An asserted callable made here is its held
        // expression; one already held is its `Owning`, which the runtime consumes directly.
        if let UnwindFunction::CatchUnwind = function
            && let [argument] = arguments
            && let Type::Std(StdType::AssertUnwindSafe, _) = argument.ty
        {
            let value = match asserted(argument) {
                Some(held) => self.one(std::slice::from_ref(held), span, out)?,
                None => self.one(arguments, span, out)?,
            };
            return Some(lowered(value));
        }
        let value = self.one(arguments, span, out)?;
        // A callable generic code holds with the locations a call hands is called by the
        // runtime as the standard library calls it.
        if let UnwindFunction::CatchUnwind = function
            && let [argument] = arguments
        {
            let called = self.called_by_library(value, &argument.ty, span, out)?;
            return Some(lowered(called));
        }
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
        let Some(caller) = call.caller else {
            self.module
                .error(span, "rydshift: `panic_any` without its caller location");
            return None;
        };
        Some(
            Runtime::Panics
                .value()
                .member("panicAny")
                .call_with(vec![
                    crate::swift::Argument::unlabelled(payload),
                    crate::swift::Argument {
                        label: Some("at".to_owned()),
                        value: self.caller_location(caller, span)?,
                    },
                ])
                .tried(),
        )
    }
}

/// What `AssertUnwindSafe(value)` is made of, where `expression` makes one.
fn asserted(expression: &Expression) -> Option<&Expression> {
    let ExpressionKind::Call { call, arguments } = &expression.kind else {
        return None;
    };
    let CallItem::Std(StdItem::Collection(CollectionFunction::AssertUnwindSafeNew)) = call.item
    else {
        return None;
    };
    match arguments.as_slice() {
        [held] => Some(held),
        [] | [_, _, ..] => None,
    }
}
