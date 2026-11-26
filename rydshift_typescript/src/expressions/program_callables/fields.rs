//! A struct or an enum of the program's whose fields hold a value of the program's that
//! implements a function trait, where generic code takes that field's type parameter as a
//! function: each such field turned, in place, into what generic code takes, or back.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use oxc_span::SPAN;
use rydshift_ir::adt::{AdtKind, Representation};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::javascript::AdtField;
use super::Called;

/// Which way a conversion goes: into what generic code takes, or back to the program's values.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Direction {
    Handed,
    GivenBack,
}

/// A struct or an enum whose fields are being turned, and the function that turns them, which
/// a field of the same type inside it calls.
pub(crate) struct Converting {
    declared: Type,
    actual: Type,
    direction: Direction,
    function: String,
    recurs: bool,
}

/// rustc's default `recursion_limit`, past which it instantiates no type.
const RECURSION_LIMIT: usize = 128;

impl<'a> TsCodegen<'_, 'a> {
    /// Whether the struct or enum `actual`, which the callee declares as `declared`, holds a
    /// value of the program's that implements a function trait in a field generic code takes as
    /// a function.
    pub(super) fn adt_holds_program_callable(
        &self,
        declared: &Type,
        actual: &Type,
        Called { call, generics }: Called<'_>,
        within: &mut Vec<Type>,
    ) -> bool {
        let (Type::Adt(symbol, held, held_constants), Type::Adt(made_symbol, made, made_constants)) =
            (declared, actual)
        else {
            return false;
        };
        // A type that holds itself is met again; one whose arguments grow as it nests holds no
        // value deeper than rustc instantiates a type.
        let nested = within
            .iter()
            .filter(|outer| matches!(outer, Type::Adt(outer_symbol, ..) if outer_symbol == symbol))
            .count();
        if symbol != made_symbol || within.contains(actual) || nested >= RECURSION_LIMIT {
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
                self.holds_program_callable_within(
                    &adt.field_type(&field.ty, held, held_constants),
                    &adt.field_type(&field.ty, made, made_constants),
                    Called { call, generics },
                    within,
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
        (declared, actual): (&Type, &Type),
        Called { call, generics }: Called<'_>,
        direction: Direction,
        span: SpanId,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        // A type that holds itself is turned by a function that calls itself where it does.
        let recurring = self
            .converting_adts
            .borrow_mut()
            .iter_mut()
            .find(|outer| {
                outer.declared == *declared
                    && outer.actual == *actual
                    && outer.direction == direction
            })
            .map(|outer| {
                outer.recurs = true;
                outer.function.clone()
            });
        if let Some(function) = recurring {
            return vec![js.expr_stmt(js.call(js.ident(&function), [js.ident(value)]))];
        }
        let function = self.temp("converted");
        let converted = |value: &str| {
            self.converting_adts.borrow_mut().push(Converting {
                declared: declared.clone(),
                actual: actual.clone(),
                direction,
                function: function.clone(),
                recurs: false,
            });
            let statements = self.adt_fields_turned(
                value,
                (declared, actual),
                Called { call, generics },
                direction,
                span,
            );
            let recurs = self
                .converting_adts
                .borrow_mut()
                .pop()
                .is_some_and(|outer| outer.recurs);
            (statements, recurs)
        };
        let (statements, recurs) = converted(value);
        if !recurs {
            return statements;
        }
        let param = self.temp("value");
        let (body, _) = converted(&param);
        let turn = js.arrow(
            vec![JsParam {
                name: param,
                ty: Some(self.compile_type(actual)),
                optional: false,
            }],
            Some(js.ty_undefined()),
            body,
        );
        // One statement, so what runs it as a call's cleanup keeps the function in scope.
        vec![js.block(vec![
            js.let_decl(&function, None, Some(turn), true),
            js.expr_stmt(js.call(js.ident(&function), [js.ident(value)])),
        ])]
    }

    /// The statements that turn the fields of `value` that hold such a value.
    fn adt_fields_turned(
        &self,
        value: &str,
        (declared, actual): (&Type, &Type),
        Called { call, generics }: Called<'_>,
        direction: Direction,
        span: SpanId,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let (Type::Adt(symbol, held, held_constants), Type::Adt(_, made, made_constants)) =
            (declared, actual)
        else {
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
                let field_declared = adt.field_type(&field.ty, held, held_constants);
                let field_actual = adt.field_type(&field.ty, made, made_constants);
                if !self.holds_program_callable(
                    &field_declared,
                    &field_actual,
                    Called { call, generics },
                ) {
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
                            Called { call, generics },
                            span,
                        ),
                        Direction::GivenBack => self.program_values_in(
                            read,
                            &field_declared,
                            &field_actual,
                            Called { call, generics },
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
                converted
                    .push(js.expr_stmt(js.assign(js.target_member(js.ident(value), key), made)));
            }
            if converted.is_empty() {
                continue;
            }
            match fields.kind {
                AdtKind::Struct => statements.extend(converted),
                AdtKind::Enum => {
                    let tag = js.member(js.ident(value), AdtField::Tag.as_str());
                    let test = js.binary(
                        tag,
                        BinaryOperator::StrictEquality,
                        js.string(&variant.name),
                    );
                    statements.push(js.if_stmt(test, converted, None));
                }
            }
        }
        statements
    }
}
