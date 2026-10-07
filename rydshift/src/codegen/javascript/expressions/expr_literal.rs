use super::JsCodegen;
use crate::codegen::Codegen;
use crate::codegen::javascript::shim_tracker::ShimType;
use crate::registry::{GenericParam, PrimitiveType, ResolvedType, SymbolId, SymbolInfo};
use crate::semantic::{ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral};
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, Expression, Ident, IdentifierName, NumberBase,
    ObjectPropertyKind, PropertyKey, PropertyKind, Str,
};
use oxc_span::SPAN;
use std::collections::HashMap;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_literal(
        &self,
        literal: &ResolvedLiteral,
        resolved_type: Option<&ResolvedType>,
    ) -> Expression<'a> {
        match literal {
            ResolvedLiteral::String(value) => {
                Expression::new_string_literal(SPAN, Str::from_str_in(value, self), None, self)
            }
            ResolvedLiteral::Char(value) => {
                let string = value.to_string();
                Expression::new_string_literal(SPAN, Str::from_str_in(&string, self), None, self)
            }
            ResolvedLiteral::Number(number) => {
                if matches!(
                    resolved_type,
                    Some(ResolvedType::Primitive(PrimitiveType::BigInt))
                ) {
                    return self.bigint_from_string(number);
                }

                let is_integer =
                    !number.contains('.') && !number.contains('e') && !number.contains('E');
                if is_integer {
                    let needs_bigint = number
                        .parse::<i64>()
                        .map_or(true, |value| value.unsigned_abs() > 9_007_199_254_740_991);
                    if needs_bigint {
                        return self.bigint_from_string(number);
                    }
                }

                Expression::new_numeric_literal(
                    SPAN,
                    number.parse().unwrap_or(0.0),
                    None,
                    NumberBase::Decimal,
                    self,
                )
            }
            ResolvedLiteral::BigInt(number) => self.bigint_from_string(number),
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
            [Argument::from(Expression::new_string_literal(
                SPAN,
                Str::from_str_in(value, self),
                None,
                self,
            ))],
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
        array_expr: Expression<'a>,
        _element_type: &ResolvedType,
    ) -> Expression<'a> {
        if self.is_vec_constructor(&array_expr) {
            return array_expr;
        }

        self.shim_tracker().mark_used(ShimType::Vec);
        Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Vec", self),
                IdentifierName::new(SPAN, "from", self),
                false,
                self,
            ),
            None,
            [Argument::from(array_expr)],
            false,
            self,
        )
    }

    pub(crate) fn compile_struct_literal(
        &self,
        struct_id: SymbolId,
        fields: &[(String, ResolvedExpression)],
        _resolved_type: &ResolvedType,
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

        let properties = ArenaVec::from_iter_in(
            fields.iter().map(|(name, value)| {
                let field_type = field_types.get(name);
                let field_is_bigint = field_type.is_some_and(|resolved_type| {
                    matches!(
                        resolved_type,
                        ResolvedType::Primitive(PrimitiveType::BigInt)
                    )
                });
                let is_vec_field = field_type.is_some_and(|resolved_type| {
                    matches!(
                        resolved_type,
                        ResolvedType::Generic(generic) if generic.base.name == "Vec"
                    )
                });

                let compiled_value = if is_vec_field
                    && let Some(vec_type) = field_type
                    && let ResolvedExpressionKind::ArrayLiteral(elements) = &value.kind
                {
                    self.compile_array_literal(elements, vec_type)
                } else {
                    self.compile_expr(value)
                };
                let final_value = if field_is_bigint && !self.is_bigint_expr(&compiled_value) {
                    self.wrap_in_bigint(compiled_value)
                } else {
                    compiled_value
                };
                let property_name = name.to_case(Case::Camel);
                ObjectPropertyKind::new_object_property(
                    SPAN,
                    PropertyKind::Init,
                    PropertyKey::new_static_identifier(
                        SPAN,
                        Ident::from_str_in(&property_name, self),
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

        Expression::new_object_expression(SPAN, properties, self)
    }

    pub(crate) fn compile_tuple_literal(&self, elements: &[ResolvedExpression]) -> Expression<'a> {
        let compiled = ArenaVec::from_iter_in(
            elements
                .iter()
                .map(|element| ArrayExpressionElement::from(self.compile_expr(element))),
            self,
        );
        Expression::new_array_expression(SPAN, compiled, self)
    }

    pub(crate) fn compile_array_literal(
        &self,
        elements: &[ResolvedExpression],
        array_type: &ResolvedType,
    ) -> Expression<'a> {
        let vec_element_type = self.get_vec_element_type(array_type);
        let compiled = ArenaVec::from_iter_in(
            elements.iter().map(|element| {
                let expression = if let Some(element_type) = vec_element_type
                    && matches!(
                        element_type,
                        ResolvedType::Generic(generic) if generic.base.name == "Vec"
                    )
                    && let ResolvedExpressionKind::ArrayLiteral(inner_elements) = &element.kind
                {
                    self.compile_array_literal(inner_elements, element_type)
                } else {
                    self.compile_expr(element)
                };
                ArrayExpressionElement::from(expression)
            }),
            self,
        );
        let array_expr = Expression::new_array_expression(SPAN, compiled, self);

        if let Some(element_type) = vec_element_type {
            return self.wrap_with_vec_from(array_expr, element_type);
        }
        array_expr
    }
}
