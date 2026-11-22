//! `std::panic`'s `catch_unwind`, `resume_unwind` and `panic_any`: a panic's payload as Rust's
//! `Box<dyn Any + Send>` holds it, told apart from a message by rustc's identities of `&'static
//! str` and `String`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::locations::LocationMember;
use super::super::runtime::RuntimeValue;

/// A function of the runtime's `Unwind` namespace.
#[derive(Clone, Copy)]
enum UnwindMember {
    CatchUnwind,
    ResumeUnwind,
    PanicAny,
    SetHook,
    TakeHook,
    HookPayload,
    HookPayloadAsStr,
    HookLocation,
}

impl UnwindMember {
    const fn as_str(self) -> &'static str {
        match self {
            Self::CatchUnwind => "catchUnwind",
            Self::ResumeUnwind => "resumeUnwind",
            Self::PanicAny => "panicAny",
            Self::SetHook => "setHook",
            Self::TakeHook => "takeHook",
            Self::HookPayload => "hookPayload",
            Self::HookPayloadAsStr => "hookPayloadAsStr",
            Self::HookLocation => "hookLocation",
        }
    }
}

/// A call of `std::panic` that is handed or gives a panic's payload.
#[derive(Clone, Copy)]
enum Caught {
    CatchUnwind,
    ResumeUnwind,
    PanicAny,
}

impl Caught {
    const fn member(self) -> UnwindMember {
        match self {
            Self::CatchUnwind => UnwindMember::CatchUnwind,
            Self::ResumeUnwind => UnwindMember::ResumeUnwind,
            Self::PanicAny => UnwindMember::PanicAny,
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// A call of `std::panic`, or of `Location`: a hook, what it is handed, and where a panic
    /// began.
    pub(crate) fn unwind_call(
        &self,
        function: UnwindFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let unwind = |member: UnwindMember, arguments: Vec<JsExpression<'a>>| {
            self.js.call(
                self.runtime_member(RuntimeValue::Unwind, member.as_str()),
                arguments,
            )
        };
        let location = |member: LocationMember, arguments: Vec<JsExpression<'a>>| {
            self.js.call(
                self.runtime_member(RuntimeValue::Location, member.as_str()),
                arguments,
            )
        };
        let caught = match function {
            UnwindFunction::CatchUnwind => Caught::CatchUnwind,
            UnwindFunction::ResumeUnwind => Caught::ResumeUnwind,
            UnwindFunction::PanicAny => Caught::PanicAny,
            UnwindFunction::SetHook => return unwind(UnwindMember::SetHook, values.collect()),
            UnwindFunction::TakeHook => return unwind(UnwindMember::TakeHook, Vec::new()),
            UnwindFunction::HookInfoLocation => {
                return unwind(UnwindMember::HookLocation, values.collect());
            }
            UnwindFunction::HookInfoPayload | UnwindFunction::HookInfoPayloadAsStr => {
                let Some(identities) = self.payload_identities(span) else {
                    return self.js.undefined();
                };
                let member = if function == UnwindFunction::HookInfoPayload {
                    UnwindMember::HookPayload
                } else {
                    UnwindMember::HookPayloadAsStr
                };
                return unwind(member, values.chain([identities]).collect());
            }
            // Where `caller` is called: its own site, or what a `#[track_caller]` function was
            // handed.
            UnwindFunction::LocationCaller => {
                return match self.handed_caller(caller, span) {
                    Some(location) => location,
                    None => self.rejected(
                        span,
                        "rydshift: `Location::caller` without its caller location",
                    ),
                };
            }
            UnwindFunction::LocationFile => {
                return location(LocationMember::File, values.collect());
            }
            UnwindFunction::LocationLine => {
                return location(LocationMember::Line, values.collect());
            }
            UnwindFunction::LocationColumn => {
                return location(LocationMember::Column, values.collect());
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
        let arguments = match caught {
            // An `AssertUnwindSafe` called calls what it holds.
            Caught::CatchUnwind => {
                let call = if matches!(argument.ty, Type::Std(StdType::AssertUnwindSafe, _)) {
                    self.js.member(value, "0")
                } else {
                    value
                };
                vec![call, identities]
            }
            Caught::ResumeUnwind => vec![value, identities],
            Caught::PanicAny => {
                let any = impls
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Any));
                let Some(identity) = any.and_then(|proof| self.type_identity(proof, span)) else {
                    return self.rejected(
                        span,
                        "rydshift: a `panic_any` without the `Any` of its payload",
                    );
                };
                // `panic_any` tracks its caller, which is where the panic begins.
                let Some(location) = self.handed_caller(caller, span) else {
                    return self
                        .rejected(span, "rydshift: a `panic_any` without its caller location");
                };
                // The layout of the payload, which the proof carries and the payload keeps.
                let Some(layout) =
                    any.and_then(|proof| self.site_layouts(proof.layouts, span).into_iter().next())
                else {
                    return self.rejected(
                        span,
                        "rydshift: a payload boxed as `dyn Any` without its layout",
                    );
                };
                let mut arguments = vec![value, identity, identities, location, layout];
                arguments.extend(self.drop_function(&argument.ty));
                arguments
            }
        };
        unwind(caught.member(), arguments)
    }

    /// A panic of `message`, a `&'static str`, which is its payload, begun at `location`.
    pub(crate) fn literal_panic(
        &self,
        message: JsExpression<'a>,
        location: Option<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime(RuntimeValue::PanicLiteral),
            std::iter::once(message).chain(location),
        )
    }

    /// A panic of `message`, a `String`, which is its payload, begun at `location`.
    pub(crate) fn formatted_panic(
        &self,
        message: JsExpression<'a>,
        location: Option<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime(RuntimeValue::PanicFormatted),
            std::iter::once(message).chain(location),
        )
    }

    /// rustc's identities of the types of a panic's message, which the runtime tells a payload
    /// that is text by.
    fn payload_identities(&self, span: SpanId) -> Option<JsExpression<'a>> {
        let Some(identities) = &self.krate.payload_identities else {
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
            // Their layouts on the target, which a payload of text keeps.
            (
                "literalLayout".to_string(),
                self.known_layout(&identities.static_str_layout, span)?,
            ),
            (
                "formattedLayout".to_string(),
                self.known_layout(&identities.string_layout, span)?,
            ),
        ]))
    }
}
