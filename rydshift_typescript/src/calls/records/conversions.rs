//! The records of standard impls of the conversion traits: `Into`, `TryFrom` and `TryInto`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::non_zero::held_integer;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::expressions::coercions::MadeObject;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a standard impl of `From`: a box of a trait object made of the value, a
    /// collection built of an array or a vector as a call of `from` builds it, a `Cow` of what it
    /// borrows or owns, or the conversion between standard types a call of it makes.
    pub(super) fn record_of_from(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        let Some(source) = bound.trait_ref.types().next() else {
            self.error(
                span,
                "rydshift: a `From` proof without the type it converts",
            );
            return None;
        };
        let converted = self.standard_from(bound, source, self.js.ident(parameter), span)?;
        Some(self.js.object([(
            TraitMethod::From.as_str().to_string(),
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

    /// `value`, a `source`, as the standard impl of `From` `bound` proves makes it.
    pub(crate) fn standard_from(
        &self,
        bound: &Proof,
        source: &Type,
        value: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let target = &bound.trait_ref.self_ty;
        // `impl<T> From<T> for T`: the value is its own conversion.
        if source == target {
            return Some(value);
        }
        Some(
            if let Type::Std(StdType::Box, arguments) = target
                && let Some(Type::TraitObject(object)) = arguments.first()
            {
                let value = if self.addressed_reference(source) {
                    self.js.member(value, "v")
                } else {
                    value
                };
                match self.error_text(value, source.peel_references()) {
                    Ok(text) => self.text_error(text, bound.layouts, span),
                    Err(value) => {
                        let Some(proof) = bound
                            .nested
                            .iter()
                            .find(|proof| proof.trait_ref.trait_id == object.trait_id)
                        else {
                            self.error(
                        span,
                        "rydshift: `?` conversion to a trait object lacks its implementation proof",
                    );
                            return None;
                        };
                        // The box owns the value it is made from.
                        self.trait_object(
                            value,
                            MadeObject {
                                trait_id: object.trait_id,
                                proof,
                                layout: bound.layouts,
                                owned: Some(source),
                                copy: bound.object_copy.as_deref(),
                                lent: None,
                            },
                            span,
                        )
                    }
                }
            } else if let Type::Std(StdType::Cow, _) = target {
                self.cow_made(source, value)
            } else if let Some(kind) = CollectionKind::of(target) {
                self.collection_from(kind, value, &bound.nested, bound.layouts, target, span)
            } else {
                self.converted(
                    value,
                    source,
                    target,
                    std::slice::from_ref(bound),
                    bound.layouts,
                    span,
                )
            },
        )
    }

    /// The record of a standard impl of `TryFrom`: the fallible conversion a call of it makes.
    pub(super) fn try_from_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        let Some(source) = bound.trait_ref.types().next() else {
            self.error(
                span,
                "rydshift: a `TryFrom` proof without the type it converts",
            );
            return None;
        };
        let converted = self.standard_try_from(bound, source, self.js.ident(parameter), span)?;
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

    /// `value`, a `source`, converted by the standard library's `TryFrom` `bound` proves: by the
    /// `Into` of the impl of every type that has one, or the fallible conversion a call of it
    /// makes.
    fn standard_try_from(
        &self,
        bound: &Proof,
        source: &Type,
        value: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let into = bound
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Into));
        match into {
            Some(into) => self.tried_by_into(into, value, span),
            None => Some(self.try_cast(value, source, &bound.trait_ref.self_ty, span)),
        }
    }

    /// `value` converted by `impl<T, U: Into<T>> TryFrom<U> for T`, of which `into` proves the
    /// bound: `Ok` of that `into`, which tracks its caller and is handed the library's line.
    pub(crate) fn tried_by_into(
        &self,
        into: &Proof,
        value: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let mut arguments = vec![value];
        arguments.extend(self.caller_location(
            CallerLocation::Std(StdPanicSite::Library(LibrarySite::TryFromInto)),
            span,
        ));
        let made = self.js.call(
            self.js
                .member(self.trait_record(into, span)?, TraitMethod::Into.as_str()),
            arguments,
        );
        Some(self.js.call(self.runtime(RuntimeValue::Ok), [made]))
    }

    /// The record of `TryInto`, which every type has through the `TryFrom` of its target: that
    /// impl's conversion, the standard library's or the record of the one that is not.
    pub(super) fn try_into_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        let Some(target) = bound.trait_ref.types().next() else {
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
            // The standard library's `TryFrom` of the target converts as its record does.
            Some(from) => self.standard_try_from(
                from,
                &bound.trait_ref.self_ty,
                self.js.ident(parameter),
                span,
            )?,
            None => self.try_cast(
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
        let converted = match (&from.source, from.trait_ref.types().next()) {
            // A `From` of the standard library is a conversion the back end knows.
            (ProofSource::Standard | ProofSource::Builtin, Some(source)) => {
                self.standard_from(from, source, self.js.ident(parameter), span)?
            }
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

/// The proof of `Into` that `proof` is or stands on where it is of the impl of every type whose
/// `Into` makes it: the bound of `impl<T, U: Into<T>> TryFrom<U> for T`, as a call of `try_from`
/// is handed it, or that of the `TryFrom` a `TryInto` stands on.
pub(crate) fn blanket_into(proof: &Proof) -> Option<&Proof> {
    let standard =
        |proof: &Proof| matches!(proof.source, ProofSource::Standard | ProofSource::Builtin);
    if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Into) {
        return Some(proof);
    }
    if proof.trait_ref.trait_id == TraitId::Std(StdTrait::TryFrom) && standard(proof) {
        return proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Into));
    }
    None
}

/// Whether a cast makes the fallible conversion of a value of `source`: a scalar, or a `NonZero`.
pub(crate) fn cast_scalar(source: &Type) -> bool {
    let source = source.peel_references();
    matches!(
        source,
        Type::Bool | Type::Char | Type::Int(_) | Type::Float(_)
    ) || held_integer(source).is_some()
}
