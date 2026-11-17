//! A struct or an enum of the program's whose fields hold a value of the program's that
//! implements a function trait, where generic code takes that field's type parameter as a
//! function: each such field turned, in place, into what generic code takes, or back.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use oxc_span::SPAN;
use rydshift_ir::adt::{AdtKind, Representation};
use rydshift_ir::call::Call;
use rydshift_ir::generics::Generics;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::javascript::AdtField;

/// Which way a conversion goes: into what generic code takes, or back to the program's values.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Direction {
    Handed,
    GivenBack,
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether the struct or enum `actual`, which the callee declares as `declared`, holds a
    /// value of the program's that implements a function trait in a field generic code takes as
    /// a function.
    pub(super) fn adt_holds_program_callable(
        &self,
        declared: &Type,
        actual: &Type,
        call: &Call,
        generics: (Option<&Generics>, &Generics),
        within: &mut Vec<Type>,
    ) -> bool {
        let (Type::Adt(symbol, held, _), Type::Adt(made_symbol, made, _)) = (declared, actual)
        else {
            return false;
        };
        if symbol != made_symbol || within.contains(actual) {
            return false;
        }
        let Some(adt) = self.index.adt(*symbol) else {
            return false;
        };
        let Representation::Fields(fields) = &adt.representation else {
            return false;
        };
        within.push(actual.clone());
        let holds = fields.variants.iter().any(|variant| {
            variant.fields.iter().any(|field| {
                self.holds_program_callable(
                    &adt.field_type(&field.ty, held),
                    &adt.field_type(&field.ty, made),
                    call,
                    generics,
                )
            })
        });
        let _left = within.pop();
        holds
    }

    /// Statements that turn each field of `value`, a struct or an enum of type `actual` the callee
    /// declares as `declared`, that holds a value of the program's that implements a function
    /// trait into what generic code takes, or back, in place.
    pub(super) fn adt_fields_converted(
        &self,
        value: &str,
        declared: &Type,
        actual: &Type,
        call: &Call,
        generics: (Option<&Generics>, &Generics),
        direction: Direction,
        span: SpanId,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let (Type::Adt(symbol, held, _), Type::Adt(_, made, _)) = (declared, actual) else {
            return Vec::new();
        };
        let Some(adt) = self.index.adt(*symbol) else {
            return Vec::new();
        };
        let Representation::Fields(fields) = &adt.representation else {
            return Vec::new();
        };
        let mut statements = Vec::new();
        for (variant_index, variant) in fields.variants.iter().enumerate() {
            let mut converted = Vec::new();
            for (field_index, field) in variant.fields.iter().enumerate() {
                let field_declared = adt.field_type(&field.ty, held);
                let field_actual = adt.field_type(&field.ty, made);
                if !self.holds_program_callable(&field_declared, &field_actual, call, generics) {
                    continue;
                }
                let Some(key) = self
                    .naming
                    .fields
                    .get(&(adt.symbol, variant_index, field_index))
                else {
                    continue;
                };
                let read = js.member(js.ident(value), key);
                // What turning the field makes is made where the variant holds it.
                let mut made = None;
                converted.extend(self.collect(|| {
                    made = Some(match direction {
                        Direction::Handed => self.program_callables_in(
                            read,
                            &field_declared,
                            &field_actual,
                            call,
                            generics,
                            span,
                        ),
                        Direction::GivenBack => self.program_values_in(
                            read,
                            &field_declared,
                            &field_actual,
                            call,
                            generics,
                            span,
                        ),
                    });
                }));
                let Some(made) = made else {
                    continue;
                };
                // The field holds the function generic code takes where its type says the value.
                let made = JsExpression::new_ts_as_expression(
                    SPAN,
                    JsExpression::new_ts_as_expression(SPAN, made, js.ty_unknown(), js),
                    self.compile_type(&field_actual),
                    js,
                );
                converted.push(js.expr_stmt(js.assign(
                    js.target_member(js.ident(value), key),
                    made,
                )));
            }
            if converted.is_empty() {
                continue;
            }
            match fields.kind {
                AdtKind::Struct => statements.extend(converted),
                AdtKind::Enum => {
                    let tag = js.member(js.ident(value), AdtField::Tag.as_str());
                    let test =
                        js.binary(tag, BinaryOperator::StrictEquality, js.string(&variant.name));
                    statements.push(js.if_stmt(test, converted, None));
                }
            }
        }
        statements
    }
}
