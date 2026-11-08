//! The platform's values the crate declares a type for, field by field or variant by variant:
//! an enumeration's strings, a dictionary's members and a union's alternatives.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, LogicalOperator};
use rydshift_ir::host::web::{
    Conversion, DictionaryMember, EnumerationValue, UnionTest, UnionVariant,
};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::BrowserFunction;
use super::conversions::type_argument;
use crate::runtime::javascript::AdtField;

impl<'a> TsCodegen<'_, 'a> {
    /// `{ Variant: "string", ... }`, or the other way round.
    /// Each variant's name and its string, or each string and the variant it makes: the name
    /// for an enum whose variants hold nothing, otherwise the variant's object, with the token
    /// the platform's giving the string proves.
    pub(super) fn enumeration_table(
        &self,
        adt: SymbolId,
        values: &[EnumerationValue],
        to_platform: bool,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(variants) = self.variants(adt) else {
            return self.rejected(span, "rydshift: an enumeration without its variants");
        };
        let js = &self.js;
        let tagged = values.iter().any(|value| value.token.is_some());
        js.object(
            variants
                .iter()
                .zip(values)
                .enumerate()
                .map(|(index, (variant, value))| {
                    if to_platform {
                        return (variant.name.clone(), js.string(&value.value));
                    }
                    if !tagged {
                        return (value.value.clone(), js.string(&variant.name));
                    }
                    let mut fields =
                        vec![(AdtField::Tag.as_str().to_string(), js.string(&variant.name))];
                    if let Some(token) = value.token {
                        fields.push((
                            self.field_key(adt, index, 0, span),
                            self.token(token.adt, token.fields, span),
                        ));
                    }
                    (value.value.clone(), js.object(fields))
                }),
        )
    }

    pub(super) fn dictionary_to_platform(
        &self,
        dictionary: &str,
        adt: SymbolId,
        members: &[DictionaryMember],
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let mut required = Vec::new();
        let mut parts = Vec::new();
        for member in members {
            if matches!(member.conversion, Conversion::Token(_)) {
                continue;
            }
            let key = self.field_key(adt, 0, member.field, span);
            let field_ty = self.field_type(adt, member.field);
            let field = || js.member(js.ident(dictionary), &key);
            if member.optional {
                // What a field of `Option<Option<T>>` holds is its payload in a `Some`.
                let held = if matches!(member.conversion, Conversion::Optional(_)) {
                    js.call(self.runtime(RuntimeValue::UnwrapSome), [field()])
                } else {
                    field()
                };
                let present = js.object([(
                    member.name.clone(),
                    self.to_platform(held, &member.conversion, &type_argument(&field_ty), span),
                )]);
                parts.push(js.conditional(
                    js.binary(field(), BinaryOperator::StrictEquality, js.null()),
                    js.object(Vec::new()),
                    present,
                ));
            } else {
                required.push((
                    member.name.clone(),
                    self.to_platform(field(), &member.conversion, &field_ty, span),
                ));
            }
        }
        if parts.is_empty() {
            return js.object(required);
        }
        js.object_of_spreads(std::iter::once(js.object(required)).chain(parts).collect())
    }

    pub(super) fn dictionary_from_platform(
        &self,
        dictionary: &str,
        adt: SymbolId,
        members: &[DictionaryMember],
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        js.object(members.iter().map(|member| {
            let key = self.field_key(adt, 0, member.field, span);
            let field_ty = self.field_type(adt, member.field);
            let field = || js.member(js.ident(dictionary), &member.name);
            let value = if member.optional {
                let converted =
                    self.received(field(), &member.conversion, &type_argument(&field_ty), span);
                // A member whose value is `null` is a field of `Some(None)`.
                let held = if matches!(member.conversion, Conversion::Optional(_)) {
                    js.call(self.runtime(RuntimeValue::Some), [converted])
                } else {
                    converted
                };
                js.conditional(
                    js.binary(field(), BinaryOperator::StrictEquality, js.undefined()),
                    js.null(),
                    held,
                )
            } else {
                self.received(field(), &member.conversion, &field_ty, span)
            };
            (key, value)
        }))
    }

    pub(super) fn union_to_platform(
        &self,
        union: &str,
        adt: SymbolId,
        variants: &[UnionVariant],
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(definitions) = self.variants(adt) else {
            return self.rejected(span, "rydshift: a union without its variants");
        };
        let mut arms: Vec<(JsExpression<'a>, JsExpression<'a>)> = Vec::new();
        for (index, (variant, definition)) in variants.iter().zip(definitions).enumerate() {
            let key = self.field_key(adt, index, 0, span);
            let held_ty = definition
                .fields
                .first()
                .map_or(Type::Unit, |field| field.ty.clone());
            let held = js.member(js.ident(union), &key);
            let converted = self.to_platform(held, &variant.conversion, &held_ty, span);
            let test = js.binary(
                js.member(js.ident(union), AdtField::Tag.as_str()),
                BinaryOperator::StrictEquality,
                js.string(&definition.name),
            );
            arms.push((test, converted));
        }
        let Some((_, last)) = arms.pop() else {
            return self.rejected(span, "rydshift: a union without variants");
        };
        arms.into_iter()
            .rev()
            .fold(last, |otherwise, (test, value)| {
                js.conditional(test, value, otherwise)
            })
    }

    pub(super) fn union_from_platform(
        &self,
        union: &str,
        adt: SymbolId,
        variants: &[UnionVariant],
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(definitions) = self.variants(adt) else {
            return self.rejected(span, "rydshift: a union without its variants");
        };
        let unmatched = js.call(
            self.browser(BrowserFunction::Unmatched),
            [js.ident(union), js.string(&self.adt_name(adt))],
        );
        // WebIDL checks every member's test in its own order, whichever variant it is of.
        let mut tested = Vec::new();
        for (index, (variant, definition)) in variants.iter().zip(definitions).enumerate() {
            let key = self.field_key(adt, index, 0, span);
            let held_ty = definition
                .fields
                .first()
                .map_or(Type::Unit, |field| field.ty.clone());
            for test in &variant.tests {
                let value = js.object([
                    (
                        AdtField::Tag.as_str().to_string(),
                        js.string(&definition.name),
                    ),
                    (
                        key.clone(),
                        self.received(js.ident(union), &variant.conversion, &held_ty, span),
                    ),
                ]);
                tested.push((test, self.union_test(union, test), value));
            }
        }
        tested.sort_by_key(|(test, _, _)| *test);
        tested
            .into_iter()
            .rev()
            .fold(unmatched, |otherwise, (_, test, value)| match test {
                Some(test) => js.conditional(test, value, otherwise),
                None => value,
            })
    }

    /// The check of `test`, or `None` for a test every value passes.
    fn union_test(&self, value: &str, test: &UnionTest) -> Option<JsExpression<'a>> {
        let js = &self.js;
        Some(match test {
            UnionTest::Undefined => js.binary(
                js.ident(value),
                BinaryOperator::StrictEquality,
                js.undefined(),
            ),
            UnionTest::Nullish => js.logical(
                js.binary(js.ident(value), BinaryOperator::StrictEquality, js.null()),
                LogicalOperator::Or,
                js.binary(
                    js.ident(value),
                    BinaryOperator::StrictEquality,
                    js.undefined(),
                ),
            ),
            UnionTest::InstanceOf(interface) => self.is_instance(js.ident(value), interface),
            UnionTest::Buffer => {
                js.call(self.browser(BrowserFunction::IsBuffer), [js.ident(value)])
            }
            UnionTest::Callable => js.binary(
                js.type_of(js.ident(value)),
                BinaryOperator::StrictEquality,
                js.string("function"),
            ),
            UnionTest::Iterable => {
                js.call(self.browser(BrowserFunction::IsSequence), [js.ident(value)])
            }
            UnionTest::Object => js.logical(
                js.binary(
                    js.type_of(js.ident(value)),
                    BinaryOperator::StrictEquality,
                    js.string("object"),
                ),
                LogicalOperator::And,
                js.binary(js.ident(value), BinaryOperator::StrictInequality, js.null()),
            ),
            UnionTest::TypeOf(primitive) => js.binary(
                js.type_of(js.ident(value)),
                BinaryOperator::StrictEquality,
                js.string(primitive.as_str()),
            ),
            UnionTest::Any => return None,
        })
    }
}
