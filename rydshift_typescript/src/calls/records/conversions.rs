//! The records of standard impls of the conversion traits: `Into`, `TryFrom` and `TryInto`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::ordering::TraitMethod;
use super::super::super::runtime::records::RecordParameter;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a standard impl of `TryFrom`: the fallible conversion a call of it makes.
    pub(super) fn try_from_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        let Some(source) = bound.trait_ref.arguments.first() else {
            self.error(
                span,
                "rydshift: a `TryFrom` proof without the type it converts",
            );
            return None;
        };
        let into = bound
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Into));
        let converted = match into {
            // `impl<T, U: Into<T>> TryFrom<U> for T`: `Ok` of that `into`, which tracks its
            // caller and is handed the library's line.
            Some(into) => {
                let mut arguments = vec![self.js.ident(parameter)];
                arguments.extend(self.caller_location(
                    CallerLocation::Std(StdPanicSite::Library(LibrarySite::TryFromInto)),
                    span,
                ));
                let made = self.js.call(
                    self.js
                        .member(self.trait_record(into, span)?, TraitMethod::Into.as_str()),
                    arguments,
                );
                self.js.call(self.runtime(RuntimeValue::Ok), [made])
            }
            None => self.try_cast(
                self.js.ident(parameter),
                source,
                &bound.trait_ref.self_ty,
                span,
            ),
        };
        Some(self.js.object([(
            TraitMethod::TryFrom.as_str().to_string(),
            self.js.arrow_expr(
                vec![JsParam {
                    name: parameter.to_string(),
                    ty: Some(self.compile_type(source)),
                    optional: false,
                }],
                converted,
            ),
        )]))
    }

    /// The record of `TryInto`, which every type has through the `TryFrom` of its target: that
    /// impl's conversion, the standard library's or the record of the one that is not.
    pub(super) fn try_into_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        let Some(target) = bound.trait_ref.arguments.first() else {
            self.error(
                span,
                "rydshift: a `TryInto` proof without the type it converts to",
            );
            return None;
        };
        let from = bound
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::TryFrom));
        let converted = match from {
            // `try_into` tracks no caller: the `try_from` it calls reports the library's line.
            Some(from) if !matches!(from.source, ProofSource::Standard | ProofSource::Builtin) => {
                let mut arguments = vec![self.js.ident(parameter)];
                arguments.extend(self.caller_location(
                    CallerLocation::Std(StdPanicSite::Library(LibrarySite::TryIntoTryFrom)),
                    span,
                ));
                self.js.call(
                    self.js.member(
                        self.trait_record(from, span)?,
                        TraitMethod::TryFrom.as_str(),
                    ),
                    arguments,
                )
            }
            Some(_) | None => self.try_cast(
                self.js.ident(parameter),
                &bound.trait_ref.self_ty,
                target,
                span,
            ),
        };
        Some(self.js.object([(
            TraitMethod::TryInto.as_str().to_string(),
            self.js.arrow_expr(
                vec![JsParam {
                    name: parameter.to_string(),
                    ty: Some(self.compile_type(&bound.trait_ref.self_ty)),
                    optional: false,
                }],
                converted,
            ),
        )]))
    }

    /// The record of the standard library's `Into`, which converts through the `From` of the
    /// type it converts to.
    pub(super) fn conversion_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let Some(from) = bound
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::From))
        else {
            self.error(span, "rydshift: an `Into` proof without its `From` proof");
            return None;
        };
        let parameter = RecordParameter::Value.as_str();
        let converted = match (&from.source, from.trait_ref.arguments.first()) {
            // A `From` of the standard library is a conversion the back end knows.
            (ProofSource::Standard | ProofSource::Builtin, Some(source)) => self.converted(
                self.js.ident(parameter),
                source,
                &from.trait_ref.self_ty,
                std::slice::from_ref(from),
                from.layouts,
                span,
            ),
            // `into` tracks its caller and hands its location to the `from` it calls.
            _ => self.js.call(
                self.js
                    .member(self.trait_record(from, span)?, TraitMethod::From.as_str()),
                [
                    self.js.ident(parameter),
                    self.js.ident(&self.location_param().name),
                ],
            ),
        };
        Some(self.js.object([(
            TraitMethod::Into.as_str().to_string(),
            self.js.arrow_expr(
                vec![
                    JsParam {
                        name: parameter.to_string(),
                        ty: Some(self.compile_type(&bound.trait_ref.self_ty)),
                        optional: false,
                    },
                    self.location_param(),
                ],
                converted,
            ),
        )]))
    }
}
