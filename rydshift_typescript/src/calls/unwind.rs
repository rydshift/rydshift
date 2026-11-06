//! `std::panic`'s `catch_unwind`, `resume_unwind` and `panic_any`: a panic's payload as Rust's
//! `Box<dyn Any + Send>` holds it, told apart from a message by rustc's identities of `&'static
//! str` and `String`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::untranslated::Untranslated;

/// A function of the runtime's `Unwind` namespace.
#[derive(Clone, Copy)]
enum UnwindMember {
    CatchUnwind,
    ResumeUnwind,
    PanicAny,
}

impl UnwindMember {
    const fn as_str(self) -> &'static str {
        match self {
            Self::CatchUnwind => "catchUnwind",
            Self::ResumeUnwind => "resumeUnwind",
            Self::PanicAny => "panicAny",
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// A call of `std::panic`: the hook and what it is handed are not translated.
    pub(crate) fn unwind_call(
        &self,
        function: UnwindFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let member = match function {
            UnwindFunction::CatchUnwind => UnwindMember::CatchUnwind,
            UnwindFunction::ResumeUnwind => UnwindMember::ResumeUnwind,
            UnwindFunction::PanicAny => UnwindMember::PanicAny,
            UnwindFunction::SetHook
            | UnwindFunction::TakeHook
            | UnwindFunction::HookInfoPayload
            | UnwindFunction::HookInfoPayloadAsStr
            | UnwindFunction::HookInfoLocation
            | UnwindFunction::LocationCaller
            | UnwindFunction::LocationFile
            | UnwindFunction::LocationLine
            | UnwindFunction::LocationColumn => {
                return self.reject_untranslated(Untranslated::PanicHooks, span);
            }
        };
        let (Some(argument), Some(value)) = (arguments.first(), values.next()) else {
            return self.rejected(
                span,
                "rydshift: a call of `std::panic` without its argument",
            );
        };
        let Some(identities) = self.payload_identities(span) else {
            return self.js.undefined();
        };
        let arguments = match member {
            // An `AssertUnwindSafe` called calls what it holds.
            UnwindMember::CatchUnwind => {
                let call = if matches!(argument.ty, Type::Std(StdType::AssertUnwindSafe, _)) {
                    self.js.member(value, "0")
                } else {
                    value
                };
                vec![call, identities]
            }
            UnwindMember::ResumeUnwind => vec![value, identities],
            UnwindMember::PanicAny => {
                let Some(identity) = impls
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Any))
                    .and_then(|proof| self.type_identity(proof, span))
                else {
                    return self.rejected(
                        span,
                        "rydshift: a `panic_any` without the `Any` of its payload",
                    );
                };
                let mut arguments = vec![value, identity, identities];
                arguments.extend(self.drop_function(&argument.ty, span));
                arguments
            }
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Unwind, member.as_str()),
            arguments,
        )
    }

    /// A panic of `message`, a `&'static str`, which is its payload.
    pub(crate) fn literal_panic(&self, message: JsExpression<'a>) -> JsExpression<'a> {
        self.js.call(
            self.runtime(RuntimeValue::Panic),
            [message, self.runtime(RuntimeValue::LiteralPayload)],
        )
    }

    /// rustc's identities of the types of a panic's message, which the runtime tells a payload
    /// that is text by.
    fn payload_identities(&self, span: SpanId) -> Option<JsExpression<'a>> {
        let Some(identities) = self.krate.payload_identities else {
            self.error(
                span,
                "rydshift: a caught panic in a crate that reaches no `String`",
            );
            return None;
        };
        Some(self.js.object([
            (
                "literal".to_string(),
                self.js.string(&identities.static_str.to_string()),
            ),
            (
                "formatted".to_string(),
                self.js.string(&identities.string.to_string()),
            ),
        ]))
    }
}
