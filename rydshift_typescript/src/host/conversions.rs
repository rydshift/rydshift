//! Values between their Rust representation and the platform's. Most are the same value; the
//! rest go through the runtime's `Browser`, whose functions type what they are handed, so the
//! arrows written here are typed by where they are passed.

use oxc_ast::ast::{Expression as JsExpression, LogicalOperator};
use rydshift_ir::host::web::{Conversion, ExceptionTest, Exceptions};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::BrowserFunction;
use crate::decisions::IntegerHolding;
use crate::runtime::RuntimeValue;
use crate::runtime::javascript::AdtField;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of the Rust type `ty`, as the platform takes it.
    pub(super) fn to_platform(
        &self,
        value: JsExpression<'a>,
        conversion: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let held = ty;
        let ty = ty.peel_references();
        match conversion {
            Conversion::Same if self.is_string_object(ty) => js.member(value, "text"),
            // Text a value holds is where it lies, in a crate that reads that.
            Conversion::Same if *ty == Type::Str && self.addressed_reference(held) => {
                js.call(self.runtime(RuntimeValue::Deref), [value])
            }
            // A worker's function is named by the module written for it, not handed over.
            Conversion::Same
            | Conversion::Char
            | Conversion::Unit
            | Conversion::Future
            | Conversion::Entry(_) => value,
            Conversion::Token(_) => js.undefined(),
            // A program that holds every integer as a number holds a 64-bit one as the platform does.
            Conversion::Wide { .. } if self.program.integers == IntegerHolding::Number => value,
            Conversion::Wide { .. } => js.call(self.browser(BrowserFunction::ToNumber), [value]),
            // A program that holds every integer as a number makes the platform's `bigint`.
            Conversion::Bigint { .. } if self.program.integers == IntegerHolding::Number => {
                js.call(self.browser(BrowserFunction::ToBigint), [value])
            }
            Conversion::Bigint { .. } => value,
            Conversion::Tuple(parts)
                if parts
                    .iter()
                    .zip(tuple_parts(ty))
                    .all(|(part, held)| self.crosses_same(part, &held)) =>
            {
                value
            }
            Conversion::Tuple(parts) => {
                self.applied(BrowserFunction::Mapped, value, "tuple", |tuple| {
                    self.tuple_parts(tuple, parts, ty, span, Self::to_platform)
                })
            }
            Conversion::Optional(inner) if self.crosses_same(inner, &type_argument(ty)) => value,
            Conversion::Optional(inner) => {
                let held = type_argument(ty);
                self.applied(BrowserFunction::Optional, value, "held", |part| {
                    self.to_platform(js.ident(part), inner, &held, span)
                })
            }
            Conversion::Sequence(inner) if self.crosses_same(inner, &element_type(ty)) => value,
            Conversion::Sequence(inner) => {
                let element = element_type(ty);
                self.applied(BrowserFunction::ToSequence, value, "element", |part| {
                    self.to_platform(js.ident(part), inner, &element, span)
                })
            }
            Conversion::Bytes => js.call(self.browser(BrowserFunction::ToBytes), [value]),
            Conversion::Record(inner) if self.crosses_same(inner, &record_value_type(ty)) => {
                js.call(self.browser(BrowserFunction::ToRecord), [value])
            }
            Conversion::Record(inner) => {
                let held = record_value_type(ty);
                self.applied(BrowserFunction::ToRecord, value, "value", |part| {
                    self.to_platform(js.ident(part), inner, &held, span)
                })
            }
            // A variant of an enum where some hold a token is told by its tag.
            Conversion::Enumeration { adt, values } => {
                let key = if values.iter().any(|value| value.token.is_some()) {
                    js.member(value, AdtField::Tag.as_str())
                } else {
                    value
                };
                js.call(
                    self.browser(BrowserFunction::ToEnumeration),
                    [key, self.enumeration_table(*adt, values, true, span)],
                )
            }
            Conversion::Detected {
                adt, value: inner, ..
            } => {
                let held = self.detected_type(*adt, ty);
                let field = js.member(value, &self.field_key(*adt, 0, 1, span));
                self.to_platform(field, inner, &held, span)
            }
            Conversion::Dictionary { adt, members } => {
                self.applied(BrowserFunction::Mapped, value, "dictionary", |dictionary| {
                    self.dictionary_to_platform(dictionary, *adt, members, span)
                })
            }
            Conversion::Recursive { adt, value: inner } => {
                self.recursive_to_platform(value, *adt, inner, ty, span)
            }
            Conversion::Recurse(adt) => self.recursive_to_platform.borrow().get(adt).map_or_else(
                || {
                    self.rejected(
                        span,
                        "rydshift: a recursive web conversion without its root",
                    )
                },
                |name| js.call(js.ident(name), [value]),
            ),
            Conversion::Union { adt, variants } => {
                self.applied(BrowserFunction::Mapped, value, "union", |union| {
                    self.union_to_platform(union, *adt, variants, span)
                })
            }
            Conversion::Callback {
                kind,
                arguments,
                output,
            } => self.callback_to_platform(value, *kind, arguments, output, ty, span),
            Conversion::Attempt { .. }
            | Conversion::Promise { .. }
            | Conversion::Present { .. } => self.rejected(
                span,
                "rydshift: what only a binding gives is handed to the platform",
            ),
            Conversion::Arguments { .. } => self.rejected(
                span,
                "rydshift: an operation's arguments are handed other than as a call's last operand",
            ),
        }
    }

    /// `value`, as the platform gives it, as a value of the Rust type `ty`.
    pub(super) fn received(
        &self,
        value: JsExpression<'a>,
        conversion: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let ty = ty.peel_references();
        match conversion {
            Conversion::Same if self.is_string_object(ty) => js.call(
                self.runtime_member(RuntimeValue::RustString, "from"),
                [value],
            ),
            Conversion::Same | Conversion::Future => value,
            Conversion::Char => js.call(self.browser(BrowserFunction::FromChar), [value]),
            // A name has nothing to evaluate; anything else is evaluated for what it does.
            Conversion::Unit if matches!(value, JsExpression::Identifier(_)) => js.undefined(),
            Conversion::Unit => js.sequence([value, js.undefined()]),
            Conversion::Wide { .. } if self.program.integers == IntegerHolding::Number => value,
            Conversion::Wide { .. } => js.call(self.browser(BrowserFunction::ToBigint), [value]),
            Conversion::Bigint { signed } => {
                let checked = js.call(
                    self.browser(BrowserFunction::FromBigint),
                    [value, js.bool(*signed)],
                );
                if self.program.integers == IntegerHolding::Number {
                    js.call(self.browser(BrowserFunction::ToNumber), [checked])
                } else {
                    checked
                }
            }
            // An array the platform gives is copied part by part, as a sequence is.
            Conversion::Tuple(parts) => {
                self.applied(BrowserFunction::Mapped, value, "tuple", |tuple| {
                    self.tuple_parts(tuple, parts, ty, span, Self::received)
                })
            }
            // What the platform gives for nothing is `null`, or `undefined` where it is a
            // JavaScript `Map`'s or a global's.
            Conversion::Optional(inner) if self.crosses_same(inner, &type_argument(ty)) => {
                js.logical(value, LogicalOperator::Coalesce, js.null())
            }
            Conversion::Optional(inner) => {
                let held = type_argument(ty);
                self.applied(BrowserFunction::Optional, value, "held", |part| {
                    self.received(js.ident(part), inner, &held, span)
                })
            }
            Conversion::Sequence(inner) => {
                let element = element_type(ty);
                if self.crosses_same(inner, &element) {
                    js.call(self.browser(BrowserFunction::FromSequence), [value])
                } else {
                    self.applied(BrowserFunction::FromSequence, value, "element", |part| {
                        self.received(js.ident(part), inner, &element, span)
                    })
                }
            }
            Conversion::Bytes => js.call(self.browser(BrowserFunction::FromBytes), [value]),
            Conversion::Record(inner) if self.crosses_same(inner, &record_value_type(ty)) => {
                js.call(self.browser(BrowserFunction::FromRecord), [value])
            }
            Conversion::Record(inner) => {
                let held = record_value_type(ty);
                self.applied(BrowserFunction::FromRecord, value, "value", |part| {
                    self.received(js.ident(part), inner, &held, span)
                })
            }
            Conversion::Enumeration { adt, values } => js.call(
                self.browser(BrowserFunction::FromEnumeration),
                [
                    value,
                    self.enumeration_table(*adt, values, false, span),
                    js.string(&self.adt_name(*adt)),
                ],
            ),
            // What the platform gives proves the scope takes it: the token is made beside it.
            Conversion::Detected {
                adt,
                token,
                value: inner,
            } => {
                let held = self.detected_type(*adt, ty);
                js.object([
                    (
                        self.field_key(*adt, 0, 0, span),
                        self.token(token.adt, token.fields, span),
                    ),
                    (
                        self.field_key(*adt, 0, 1, span),
                        self.received(value, inner, &held, span),
                    ),
                ])
            }
            Conversion::Dictionary { adt, members } => {
                self.applied(BrowserFunction::Mapped, value, "dictionary", |dictionary| {
                    self.dictionary_from_platform(dictionary, *adt, members, span)
                })
            }
            Conversion::Recursive { adt, value: inner } => {
                self.recursive_from_platform(value, *adt, inner, ty, span)
            }
            Conversion::Recurse(adt) => self.recursive_from_platform.borrow().get(adt).map_or_else(
                || {
                    self.rejected(
                        span,
                        "rydshift: a recursive web conversion without its root",
                    )
                },
                |name| js.call(js.ident(name), [value]),
            ),
            Conversion::Union { adt, variants } => {
                self.applied(BrowserFunction::Mapped, value, "union", |union| {
                    self.union_from_platform(union, *adt, variants, span)
                })
            }
            Conversion::Token(token) => self.token(token.adt, token.fields, span),
            Conversion::Callback {
                arguments, output, ..
            } => self.callback_from_platform(value, arguments, output, ty, span),
            Conversion::Attempt { .. }
            | Conversion::Promise { .. }
            | Conversion::Present { .. }
            | Conversion::Arguments { .. }
            | Conversion::Entry(_) => self.rejected(
                span,
                "rydshift: a value the platform gives that has no conversion here",
            ),
        }
    }

    /// Whether a value of `ty` is the same on both sides: `conversion` changes nothing, and it is
    /// no string the program holds as an object, or text it holds where it lies.
    fn crosses_same(&self, conversion: &Conversion, ty: &Type) -> bool {
        matches!(conversion, Conversion::Same)
            && !self.is_string_object(ty.peel_references())
            && !(*ty.peel_references() == Type::Str && self.addressed_reference(ty))
    }

    /// Whether `ty` is a string the program holds as an object.
    pub(super) fn is_string_object(&self, ty: &Type) -> bool {
        matches!(ty, Type::Std(StdType::String, _)) && self.holds_string_objects()
    }

    /// `[convert(tuple[0]), convert(tuple[1]), ...]`: each part of the tuple named `tuple`.
    fn tuple_parts(
        &self,
        tuple: &str,
        parts: &[Conversion],
        ty: &Type,
        span: SpanId,
        convert: fn(&Self, JsExpression<'a>, &Conversion, &Type, SpanId) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        js.array(
            parts
                .iter()
                .zip(tuple_parts(ty))
                .enumerate()
                .map(|(index, (part, held))| {
                    let element = js.index(
                        js.ident(tuple),
                        js.number(f64::from(u32::try_from(index).unwrap_or(u32::MAX))),
                    );
                    convert(self, element, part, &held, span)
                }),
        )
    }

    /// `Browser.function(value, (part) => body(part))`, the arrow typed by where it is passed.
    pub(super) fn applied(
        &self,
        function: BrowserFunction,
        value: JsExpression<'a>,
        hint: &str,
        body: impl FnOnce(&str) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let name = self.temp(hint);
        let arrow = self.js.arrow_expr(
            vec![JsParam {
                name: name.clone(),
                ty: None,
                optional: false,
            }],
            body(&name),
        );
        self.js.call(self.browser(function), [value, arrow])
    }

    /// `(thrown) => E | undefined`: what a binding that throws gives for an exception, and
    /// nothing for one the specification does not give it. A binding that gives whatever is
    /// thrown has none.
    pub(super) fn caught(
        &self,
        exceptions: &Exceptions,
        result: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let thrown = self.temp("thrown");
        let value = || js.ident(&thrown);
        let body = match exceptions {
            Exceptions::Any => return None,
            Exceptions::One { adt, test } => js.conditional(
                self.exception_test(value(), test),
                js.object([(self.field_key(*adt, 0, 0, span), value())]),
                js.undefined(),
            ),
            Exceptions::Several { adt, variants } => {
                let Some(definitions) = self.variants(*adt) else {
                    return Some(
                        self.rejected(span, "rydshift: exceptions without their variants"),
                    );
                };
                variants.iter().zip(definitions).enumerate().rev().fold(
                    js.undefined(),
                    |otherwise, (index, (test, definition))| {
                        let error = js.object([
                            (
                                AdtField::Tag.as_str().to_string(),
                                js.string(&definition.name),
                            ),
                            (self.field_key(*adt, index, 0, span), value()),
                        ]);
                        js.conditional(self.exception_test(value(), test), error, otherwise)
                    },
                )
            }
        };
        let error_ty = match result {
            Type::Std(StdType::Result, parts) => parts.get(1).cloned(),
            _ => None,
        };
        Some(js.arrow(
            vec![JsParam {
                name: thrown.clone(),
                ty: Some(js.ty_unknown()),
                optional: false,
            }],
            error_ty.map(|error| js.ty_union(vec![self.compile_type(&error), js.ty_undefined()])),
            vec![js.ret(Some(body))],
        ))
    }

    fn exception_test(&self, value: JsExpression<'a>, test: &ExceptionTest) -> JsExpression<'a> {
        let js = &self.js;
        match test {
            ExceptionTest::DomException(name) => js.call(
                self.browser(BrowserFunction::IsDomException),
                [value, js.string(name)],
            ),
            ExceptionTest::Error(constructor) => self.is_instance(value, constructor),
        }
    }

    /// A token of a feature the platform has: a struct whose fields are all `()`.
    pub(super) fn token(&self, adt: SymbolId, fields: usize, span: SpanId) -> JsExpression<'a> {
        let js = &self.js;
        js.object((0..fields).map(|field| (self.field_key(adt, 0, field, span), js.undefined())))
    }

    pub(super) fn field_type(&self, adt: SymbolId, field: usize) -> Type {
        self.variants(adt)
            .and_then(|variants| variants.first())
            .and_then(|variant| variant.fields.get(field))
            .map_or(Type::Unit, |field| field.ty.clone())
    }

    /// The type of the value `ty`, a detected value of the struct `adt`, holds, at `ty`'s arguments.
    pub(super) fn detected_type(&self, adt: SymbolId, ty: &Type) -> Type {
        let declared = self.field_type(adt, 1);
        let Type::Adt(_, arguments, _) = ty else {
            return declared;
        };
        declared.with_parameters(&|parameter| {
            arguments
                .get(usize::try_from(parameter.index).ok()?)
                .cloned()
        })
    }

    pub(super) fn variants(&self, adt: SymbolId) -> Option<&[rydshift_ir::adt::Variant]> {
        let fields = self.index.adt(adt)?.fields()?;
        Some(fields.variants.as_slice())
    }

    pub(super) fn adt_name(&self, adt: SymbolId) -> String {
        self.krate
            .symbols
            .get(adt)
            .map_or_else(String::new, |symbol| symbol.name.clone())
    }

    /// `Browser.isInstance(value, "Interface")`: false where the scope has no such interface.
    pub(super) fn is_instance(&self, value: JsExpression<'a>, interface: &str) -> JsExpression<'a> {
        self.js.call(
            self.browser(BrowserFunction::IsInstance),
            [value, self.js.string(interface)],
        )
    }
}

/// The types of a tuple's parts.
pub(super) fn tuple_parts(ty: &Type) -> Vec<Type> {
    if let Type::Tuple(parts) = ty.peel_references() {
        parts.to_vec()
    } else {
        Vec::new()
    }
}

/// `T` of `Option<T>`.
pub(super) fn type_argument(ty: &Type) -> Type {
    match ty.peel_references() {
        Type::Std(StdType::Option, parts) => parts.first().cloned().unwrap_or(Type::Unit),
        other => other.clone(),
    }
}

/// `V` of a record's pairs, `(String, V)`.
pub(super) fn record_value_type(ty: &Type) -> Type {
    match element_type(ty) {
        Type::Tuple(fields) => fields.get(1).cloned().unwrap_or(Type::Unit),
        other => other,
    }
}

/// The element type of a sequence.
pub(super) fn element_type(ty: &Type) -> Type {
    match ty.peel_references() {
        Type::Std(StdType::Vec, parts) => parts.first().cloned().unwrap_or(Type::Unit),
        Type::Slice(element) | Type::Array { element, .. } => element.as_ref().clone(),
        other => other.clone(),
    }
}
