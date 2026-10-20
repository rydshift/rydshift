//! The glue of a struct or an enum: its destructor, then each field in declaration order.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};

use crate::codegen::typescript::TsCodegen;
use crate::codegen::typescript::calls::records::members::runtime_bound;
use crate::codegen::typescript::runtime::RuntimeValue;
use crate::codegen::typescript::runtime::island::IslandMember;
use crate::codegen::typescript::runtime::javascript::AdtField;
use crate::ir::adt::{Adt, AdtKind, Representation, Variant};
use crate::ir::generics::GenericParamKind;
use crate::ir::symbol::{SpanId, SymbolId};
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn adt_drops(
        &self,
        symbol: SymbolId,
        arguments: &[Type],
        value: &str,
    ) -> Vec<Statement<'a>> {
        let Some(adt) = self.index.adt(symbol) else {
            return Vec::new();
        };
        let fields = match &adt.representation {
            Representation::Fields(fields) => fields,
            // The island runs the destructor and drops the fields, inside itself.
            Representation::Opaque(opaque) => {
                return opaque
                    .drop
                    .iter()
                    .map(|export| {
                        let release = self
                            .runtime_member(RuntimeValue::Island, IslandMember::Release.as_str());
                        self.js.expr_stmt(self.js.call(
                            release,
                            [
                                self.island_instance(),
                                self.js.string(export),
                                self.js.ident(value),
                            ],
                        ))
                    })
                    .collect();
            }
        };
        let mut body = Vec::new();
        if let Some(destructor) = adt.destructor
            && let Some(span) = self.symbol_span(destructor)
        {
            let mut values = vec![self.js.ident(value)];
            values.extend(self.destructor_glue(destructor, arguments, span));
            let call = self.js.call(self.symbol(destructor, span), values);
            body.push(self.js.expr_stmt(call));
        }
        match fields.kind {
            AdtKind::Struct => {
                if let Some(variant) = fields.variants.first() {
                    body.extend(self.variant_field_drops(adt, arguments, variant, 0, value));
                }
                // The fields drop after the destructor however it ends, and each whatever the
                // ones before it did.
                body = self.continuing(body);
            }
            AdtKind::Enum => {
                for (variant_index, variant) in fields.variants.iter().enumerate() {
                    let fields = self.continuing(self.variant_field_drops(
                        adt,
                        arguments,
                        variant,
                        variant_index,
                        value,
                    ));
                    if !fields.is_empty() {
                        let tag = self.js.member(self.js.ident(value), AdtField::Tag.as_str());
                        let test = self.js.binary(
                            tag,
                            BinaryOperator::StrictEquality,
                            self.js.string(&variant.name),
                        );
                        body.push(self.js.if_stmt(test, fields, None));
                    }
                }
                body = self.continuing(body);
            }
        }
        body
    }

    /// What a destructor is handed for the type parameters of its impl: the glue of the
    /// arguments the dropped type gives them.
    fn destructor_glue(
        &self,
        destructor: SymbolId,
        arguments: &[Type],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let (Some(implementation), Some(declaration)) = (
            self.index.implementation_of(destructor),
            self.index.function(destructor),
        ) else {
            return Vec::new();
        };
        if implementation
            .generics
            .bounds
            .iter()
            .any(|bound| runtime_bound(bound.trait_id))
        {
            self.error(
                span,
                "rydshift: the destructor of a type whose parameters have trait bounds is not generated yet",
            );
            return Vec::new();
        }
        let Type::Adt(_, declared) = &implementation.self_ty else {
            return Vec::new();
        };
        // The impl may list its parameters in another order than the type does.
        let selected: Vec<Type> = implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| {
                declared
                    .iter()
                    .position(|ty| *ty == Type::Parameter(param.id.clone()))
                    .and_then(|position| arguments.get(position))
                    .cloned()
                    .unwrap_or(Type::Never)
            })
            .collect();
        self.glue_arguments(
            Some(&implementation.generics),
            &declaration.function.generics,
            &selected,
            span,
        )
    }

    fn variant_field_drops(
        &self,
        adt: &Adt,
        arguments: &[Type],
        variant: &Variant,
        variant_index: usize,
        value: &str,
    ) -> Vec<Statement<'a>> {
        variant
            .fields
            .iter()
            .enumerate()
            .filter_map(|(field_index, field)| {
                let ty = self.adt_field_type(adt, arguments, &field.ty);
                let key = self
                    .naming
                    .fields
                    .get(&(adt.symbol, variant_index, field_index))?;
                self.drop_call(&ty, self.js.member(self.js.ident(value), key))
            })
            .collect()
    }
}
