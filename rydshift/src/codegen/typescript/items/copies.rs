//! Copies of local enums whose payloads may themselves need value copies.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use oxc_span::SPAN;

use super::super::TsCodegen;
use super::super::calls::instantiate::instantiate_type;
use super::super::js::{Function as JsFunction, Param as JsParam};
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ResultField;
use crate::codegen::traits::Codegen;
use crate::ir::call::Proof;
use crate::ir::symbol::{SpanId, SymbolId};
use crate::ir::types::Type;

/// The proof that `ty` is `Copy` through a bound in scope.
pub(super) fn bound_part<'proof>(parts: &'proof [Proof], ty: &Type) -> Option<&'proof Proof> {
    parts.iter().find(|proof| proof.trait_ref.self_ty == *ty)
}

impl<'a> TsCodegen<'_, 'a> {
    /// A function that copies a value of `ty`, through the proofs of `Copy` of its parts that
    /// are type parameters, `bound_parts`. None where a copy is the value itself.
    pub(in crate::codegen::typescript) fn copy_function(
        &self,
        ty: &Type,
        bound_parts: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let value = self.temp("value");
        let mut copied = None;
        let statements = self.collect(|| {
            copied = Some(self.copy_value(js.ident(&value), ty, bound_parts, span));
        });
        let copied = copied?;
        if statements.is_empty() && matches!(&copied, JsExpression::Identifier(_)) {
            return None;
        }
        let mut body = statements;
        body.push(js.ret(Some(copied)));
        Some(js.arrow(
            vec![JsParam {
                name: value,
                ty: Some(self.compile_type(ty)),
                optional: false,
            }],
            Some(self.compile_type(ty)),
            body,
        ))
    }
}

/// One variant of a copied `Result`: which side, its payload, and the proof of that payload.
pub(super) struct ResultVariantCopy<'input> {
    pub(super) name: &'input str,
    pub(super) field: ResultField,
    pub(super) payload_ty: &'input Type,
    pub(super) constructor: RuntimeValue,
    pub(super) result_ty: &'input Type,
    pub(super) bound_parts: &'input [Proof],
    pub(super) span: SpanId,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn copy_enum(
        &self,
        value: JsExpression<'a>,
        symbol: SymbolId,
        arguments: &[Type],
        ty: &Type,
        bound_parts: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let adt = self.built_fields(self.index.adt(symbol)?)?;
        let name = self.spill("copyEnum", value, ty);
        let mut copied = None;
        for (variant_index, variant) in adt.variants.iter().enumerate().rev() {
            let mut literal = None;
            let statements = self.collect(|| {
                let mut fields = vec![(
                    self.naming.tag(symbol).to_string(),
                    self.js.string(&variant.name),
                )];
                for (field_index, field) in variant.fields.iter().enumerate() {
                    let Some(key) = self
                        .naming
                        .fields
                        .get(&(symbol, variant_index, field_index))
                        .cloned()
                    else {
                        self.error(span, "rydshift: copied enum field has no output name");
                        return;
                    };
                    let field_ty = instantiate_type(&field.ty, arguments);
                    let narrowed = JsExpression::new_ts_as_expression(
                        SPAN,
                        self.js.ident(&name),
                        self.js
                            .ty_object(vec![(key.clone(), self.compile_type(&field_ty), true)]),
                        &self.js,
                    );
                    let field_value = self.js.member(narrowed, &key);
                    fields.push((
                        key,
                        self.copy_value(field_value, &field_ty, bound_parts, span),
                    ));
                }
                literal = Some(self.checked_adt_literal(self.js.object(fields), ty, false));
            });
            let mut literal = literal?;
            if !statements.is_empty() {
                let mut body = statements;
                body.push(self.js.ret(Some(literal)));
                literal = self.js.call(
                    self.js.function_expr(JsFunction {
                        type_params: Vec::new(),
                        params: Vec::new(),
                        return_type: self.compile_type(ty),
                        body,
                    }),
                    [],
                );
            }
            copied = Some(match copied {
                None => literal,
                Some(otherwise) => {
                    let tag = self
                        .js
                        .member(self.js.ident(&name), self.naming.tag(symbol));
                    let condition = self.js.binary(
                        tag,
                        BinaryOperator::StrictEquality,
                        self.js.string(&variant.name),
                    );
                    self.js.conditional(condition, literal, otherwise)
                }
            });
        }
        copied
    }

    pub(super) fn copy_result_variant(&self, variant: ResultVariantCopy<'_>) -> JsExpression<'a> {
        let ResultVariantCopy {
            name,
            field,
            payload_ty,
            constructor,
            result_ty,
            bound_parts,
            span,
        } = variant;
        let mut copied = None;
        let statements = self.collect(|| {
            let narrowed = JsExpression::new_ts_as_expression(
                SPAN,
                self.js.ident(name),
                self.js.ty_object(vec![(
                    field.as_str().to_string(),
                    self.compile_type(payload_ty),
                    true,
                )]),
                &self.js,
            );
            let payload = self.copy_value(
                self.js.member(narrowed, field.as_str()),
                payload_ty,
                bound_parts,
                span,
            );
            copied = Some(self.js.call(self.runtime(constructor), [payload]));
        });
        let Some(copied) = copied else {
            return self.rejected(span, "rydshift: copied Result payload is missing");
        };
        self.wrap_copy_branch(copied, statements, result_ty)
    }

    pub(super) fn copy_option_present(
        &self,
        name: &str,
        payload_ty: &Type,
        option_ty: &Type,
        bound_parts: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut copied = None;
        let statements = self.collect(|| {
            let payload_value = JsExpression::new_ts_as_expression(
                SPAN,
                self.js.call(
                    self.runtime(RuntimeValue::UnwrapSome),
                    [self.js.ident(name)],
                ),
                self.compile_type(payload_ty),
                &self.js,
            );
            let payload = self.copy_value(payload_value, payload_ty, bound_parts, span);
            copied = Some(self.js.call(self.runtime(RuntimeValue::Some), [payload]));
        });
        let Some(copied) = copied else {
            return self.rejected(span, "rydshift: copied Option payload is missing");
        };
        self.wrap_copy_branch(copied, statements, option_ty)
    }

    pub(in crate::codegen::typescript) fn wrap_copy_branch(
        &self,
        value: JsExpression<'a>,
        statements: Vec<Statement<'a>>,
        ty: &Type,
    ) -> JsExpression<'a> {
        if statements.is_empty() {
            return value;
        }
        let mut body = statements;
        body.push(self.js.ret(Some(value)));
        self.js.call(
            self.js.function_expr(JsFunction {
                type_params: Vec::new(),
                params: Vec::new(),
                return_type: self.compile_type(ty),
                body,
            }),
            [],
        )
    }
}
