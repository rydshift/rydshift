use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{GenericParam, PrimitiveType, ResolvedType, SymbolId, SymbolInfo};
use crate::semantic::{ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, Expression, Ident, IdentifierName, NumberBase,
    ObjectPropertyKind, PropertyKey, PropertyKind, Str, TSType, TSTypeParameterInstantiation,
};
use oxc_span::SPAN;
use std::collections::HashMap;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_literal(
        &self,
        literal: &ResolvedLiteral,
        resolved_type: Option<&ResolvedType>,
    ) -> Expression<'a> {
        match literal {
            ResolvedLiteral::String(value) => {
                Expression::new_string_literal(SPAN, Str::from_str_in(value, self), None, self)
            }
            ResolvedLiteral::Char(value) => Expression::new_string_literal(
                SPAN,
                Str::from_str_in(&value.to_string(), self),
                None,
                self,
            ),
            ResolvedLiteral::Number(value) => {
                let explicitly_bigint = matches!(
                    resolved_type,
                    Some(ResolvedType::Primitive(PrimitiveType::BigInt))
                );
                let integer = !value.contains('.') && !value.contains('e') && !value.contains('E');
                let exceeds_safe_integer = integer
                    && value
                        .parse::<i64>()
                        .map_or(true, |parsed| parsed.unsigned_abs() > 9_007_199_254_740_991);
                if explicitly_bigint || exceeds_safe_integer {
                    self.bigint_from_string(value)
                } else {
                    Expression::new_numeric_literal(
                        SPAN,
                        value.parse().unwrap_or(0.0),
                        None,
                        NumberBase::Decimal,
                        self,
                    )
                }
            }
            ResolvedLiteral::BigInt(value) => self.bigint_from_string(value),
            ResolvedLiteral::Bool(value) => Expression::new_boolean_literal(SPAN, *value, self),
            ResolvedLiteral::Unit => self.undefined_expr(),
            ResolvedLiteral::Null => Expression::new_null_literal(SPAN, self),
        }
    }

    fn bigint_from_string(&self, value: &str) -> Expression<'a> {
        Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(SPAN, "BigInt", self),
            None,
            [Argument::new_string_literal(
                SPAN,
                Str::from_str_in(value, self),
                None,
                self,
            )],
            false,
            self,
        )
    }

    fn get_vec_element_type<'b>(
        &self,
        resolved_type: &'b ResolvedType,
    ) -> Option<&'b ResolvedType> {
        let ResolvedType::Generic(generic) = resolved_type else {
            return None;
        };
        if generic.base.name != "Vec" {
            return None;
        }
        generic.params.first().and_then(|param| match param {
            GenericParam::Type(element_type) => Some(element_type),
            _ => None,
        })
    }

    fn is_vec_constructor(&self, expression: &Expression<'a>) -> bool {
        let Expression::CallExpression(call) = expression else {
            return false;
        };
        let Expression::StaticMemberExpression(member) = &call.callee else {
            return false;
        };
        let Expression::Identifier(identifier) = &member.object else {
            return false;
        };
        matches!(
            identifier.name.as_str(),
            "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap"
        ) && matches!(member.property.name.as_str(), "from" | "new")
    }

    fn wrap_with_vec_from(
        &self,
        array_expression: Expression<'a>,
        element_type: &ResolvedType,
    ) -> Expression<'a> {
        if self.is_vec_constructor(&array_expression) {
            return array_expression;
        }
        self.shim_tracker().mark_used(ShimType::Vec);
        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Vec", self),
                IdentifierName::new(SPAN, "from", self),
                false,
                self,
            ),
            Some(TSTypeParameterInstantiation::boxed(
                SPAN,
                [type_compiler.compile(element_type)],
                self,
            )),
            [Argument::from(array_expression)],
            false,
            self,
        )
    }

    pub(crate) fn compile_struct_literal(
        &self,
        struct_id: SymbolId,
        fields: &[(String, ResolvedExpression)],
        resolved_type: &ResolvedType,
    ) -> Expression<'a> {
        let field_types: HashMap<String, ResolvedType> = if let Some(SymbolInfo::Struct {
            fields: struct_fields,
            ..
        }) =
            self.module.symbol_table.get(struct_id)
        {
            struct_fields.iter().cloned().collect()
        } else {
            HashMap::new()
        };
        let properties: ArenaVec<'a, ObjectPropertyKind<'a>> = ArenaVec::from_iter_in(
            fields.iter().map(|(name, value)| {
                let field_type = field_types.get(name);
                let field_is_bigint = field_type.is_some_and(|resolved_type| {
                    matches!(resolved_type, ResolvedType::Primitive(PrimitiveType::BigInt))
                });
                let compiled_value = if let Some(field_type) = field_type
                    && matches!(field_type, ResolvedType::Generic(generic) if generic.base.name == "Vec")
                    && let ResolvedExpressionKind::ArrayLiteral(elements) = &value.kind
                {
                    self.compile_array_literal(elements, field_type)
                } else {
                    self.compile_expr(value)
                };
                let final_value = if field_is_bigint && !self.is_bigint_expr(&compiled_value) {
                    self.convert_to_bigint(compiled_value)
                } else {
                    compiled_value
                };
                ObjectPropertyKind::new_object_property(
                    SPAN,
                    PropertyKind::Init,
                    PropertyKey::new_static_identifier(
                        SPAN,
                        Ident::from_str_in(&name.to_case(Case::Camel), self),
                        self,
                    ),
                    final_value,
                    false,
                    false,
                    false,
                    self,
                )
            }),
            self,
        );
        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        Expression::new_ts_as_expression(
            SPAN,
            Expression::new_object_expression(SPAN, properties, self),
            type_compiler.compile(resolved_type),
            self,
        )
    }

    pub(crate) fn compile_tuple_literal(&self, elements: &[ResolvedExpression]) -> Expression<'a> {
        Expression::new_array_expression(
            SPAN,
            ArenaVec::from_iter_in(
                elements
                    .iter()
                    .map(|element| ArrayExpressionElement::from(self.compile_expr(element))),
                self,
            ),
            self,
        )
    }

    pub(crate) fn compile_array_literal(
        &self,
        elements: &[ResolvedExpression],
        array_type: &ResolvedType,
    ) -> Expression<'a> {
        let vec_element_type = self.get_vec_element_type(array_type);
        let compiled_elements: ArenaVec<'a, ArrayExpressionElement<'a>> = ArenaVec::from_iter_in(
            elements.iter().map(|element| {
                let compiled = if let Some(element_type) = vec_element_type
                    && matches!(element_type, ResolvedType::Generic(generic) if generic.base.name == "Vec")
                    && let ResolvedExpressionKind::ArrayLiteral(inner_elements) = &element.kind
                {
                    self.compile_array_literal(inner_elements, element_type)
                } else {
                    self.compile_expr(element)
                };
                ArrayExpressionElement::from(compiled)
            }),
            self,
        );
        let array_expression = Expression::new_array_expression(SPAN, compiled_elements, self);
        if let Some(element_type) = vec_element_type {
            return self.wrap_with_vec_from(array_expression, element_type);
        }
        let element_type = match array_type {
            ResolvedType::Array { element_type, .. } | ResolvedType::Slice(element_type) => {
                Some(element_type.as_ref())
            }
            _ => None,
        };
        if let Some(element_type) = element_type
            && matches!(element_type, ResolvedType::Tuple(_))
        {
            let type_compiler =
                TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
            return Expression::new_ts_as_expression(
                SPAN,
                array_expression,
                TSType::new_ts_array_type(SPAN, type_compiler.compile(element_type), self),
                self,
            );
        }
        array_expression
    }
}
