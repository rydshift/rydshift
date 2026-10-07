//! Expression code generation for resolved expressions.

use crate::codegen::Codegen;
use crate::codegen::shared::index_number;

mod expr_assign;
mod expr_binary;
mod expr_block;
mod expr_closure;
mod expr_constructor;
mod expr_enum;
mod expr_for;
mod expr_function;
mod expr_if;
mod expr_literal;
mod expr_loop;
mod expr_macro;
mod expr_match;
mod expr_method;
mod expr_try;
mod expr_unary;
mod expr_while;
mod helpers;

use crate::registry::{EnumVariant, PrimitiveType, ResolvedType, SymbolId, SymbolInfo};
use crate::semantic::{
    EnumVariantKind, JsGlobalConstant, ResolvedExpression, ResolvedExpressionKind,
};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
    Argument, ArrowFunctionBody, BinaryOperator, BindingPattern, Expression, FormalParameter,
    FormalParameterKind, FormalParameters, Ident, IdentifierName, NumberBase, ObjectPropertyKind,
    PropertyKey, PropertyKind, Statement, Str, UnaryOperator,
};
use oxc_span::SPAN;

pub(super) use super::JsCodegen;
use super::shim_tracker::ShimType;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_std_function_call(
        &self,
        path: &str,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        match path {
            "std::mem::drop"
            | "std::mem::take"
            | "std::mem::replace"
            | "std::convert::identity"
            | "core::convert::identity" => args.first().map_or_else(
                || self.undefined_expr(),
                |argument| self.compile_expr(argument),
            ),
            "std::mem::swap" => self.undefined_expr(),
            "std::cmp::max" | "core::cmp::max" => {
                self.static_method_call("Math", "max", self.compile_arguments(args))
            }
            "std::cmp::min" | "core::cmp::min" => {
                self.static_method_call("Math", "min", self.compile_arguments(args))
            }
            _ => {
                let function_name = match path.rsplit("::").next() {
                    Some(name) => name,
                    None => path,
                }
                .to_case(Case::Camel);
                Expression::new_call_expression(
                    SPAN,
                    Expression::new_identifier(
                        SPAN,
                        Ident::from_str_in(&function_name, self),
                        self,
                    ),
                    None,
                    self.compile_arguments(args),
                    false,
                    self,
                )
            }
        }
    }

    fn compile_arguments(&self, args: &[ResolvedExpression]) -> ArenaVec<'a, Argument<'a>> {
        ArenaVec::from_iter_in(
            args.iter()
                .map(|argument| Argument::from(self.compile_expr(argument))),
            self,
        )
    }

    pub(crate) fn compile_web_api_call(
        &self,
        global_name: &str,
        method_name: &str,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        let compiled_args = ArenaVec::from_iter_in(
            args.iter()
                .map(|argument| Argument::from(self.compile_expr(argument))),
            self,
        );
        let output_method_name = method_name.to_case(Case::Camel);
        Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, Ident::from_str_in(global_name, self), self),
                IdentifierName::new(SPAN, Ident::from_str_in(&output_method_name, self), self),
                false,
                self,
            ),
            None,
            compiled_args,
            false,
            self,
        )
    }

    pub(crate) fn compile_std_constant(&self, path: &str) -> Expression<'a> {
        match path {
            "std::f64::consts::PI" | "core::f64::consts::PI" | "f64::consts::PI" => {
                self.math_property("PI")
            }
            "std::f64::consts::E" | "core::f64::consts::E" | "f64::consts::E" => {
                self.math_property("E")
            }
            "std::f64::consts::TAU" | "core::f64::consts::TAU" | "f64::consts::TAU" => {
                Expression::new_binary_expression(
                    SPAN,
                    self.number_literal(2.0),
                    BinaryOperator::Multiplication,
                    self.math_property("PI"),
                    self,
                )
            }
            "std::f64::consts::SQRT_2" | "core::f64::consts::SQRT_2" | "f64::consts::SQRT_2" => {
                self.math_property("SQRT2")
            }
            "std::f64::consts::LN_2" | "core::f64::consts::LN_2" | "f64::consts::LN_2" => {
                self.math_property("LN2")
            }
            "std::f64::consts::LN_10" | "core::f64::consts::LN_10" | "f64::consts::LN_10" => {
                self.math_property("LN10")
            }
            "i8::MAX" | "std::i8::MAX" => self.number_literal(f64::from(i8::MAX)),
            "i8::MIN" | "std::i8::MIN" => self.number_literal(f64::from(i8::MIN)),
            "i16::MAX" | "std::i16::MAX" => self.number_literal(f64::from(i16::MAX)),
            "i16::MIN" | "std::i16::MIN" => self.number_literal(f64::from(i16::MIN)),
            "i32::MAX" | "std::i32::MAX" => self.number_literal(f64::from(i32::MAX)),
            "i32::MIN" | "std::i32::MIN" => self.number_literal(f64::from(i32::MIN)),
            "u8::MAX" | "std::u8::MAX" => self.number_literal(f64::from(u8::MAX)),
            "u16::MAX" | "std::u16::MAX" => self.number_literal(f64::from(u16::MAX)),
            "u32::MAX" | "std::u32::MAX" => self.number_literal(f64::from(u32::MAX)),
            "usize::MAX" | "std::usize::MAX" => Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Number", self),
                IdentifierName::new(SPAN, "MAX_SAFE_INTEGER", self),
                false,
                self,
            ),
            "f64::INFINITY" | "std::f64::INFINITY" => Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Number", self),
                IdentifierName::new(SPAN, "POSITIVE_INFINITY", self),
                false,
                self,
            ),
            "f64::NEG_INFINITY" | "std::f64::NEG_INFINITY" => {
                Expression::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, "Number", self),
                    IdentifierName::new(SPAN, "NEGATIVE_INFINITY", self),
                    false,
                    self,
                )
            }
            "f64::NAN" | "std::f64::NAN" => Expression::new_identifier(SPAN, "NaN", self),
            _ => self.undefined_expr(),
        }
    }

    fn number_literal(&self, value: f64) -> Expression<'a> {
        Expression::new_numeric_literal(SPAN, value, None, NumberBase::Decimal, self)
    }

    pub(crate) fn compile_await_expr(&self, inner: &ResolvedExpression) -> Expression<'a> {
        Expression::new_await_expression(SPAN, self.compile_expr(inner), self)
    }

    pub(crate) fn compile_js_global_constant(&self, constant: JsGlobalConstant) -> Expression<'a> {
        match constant {
            JsGlobalConstant::MathPi => self.math_property("PI"),
            JsGlobalConstant::MathE => self.math_property("E"),
            JsGlobalConstant::MathTau => Expression::new_binary_expression(
                SPAN,
                self.number_literal(2.0),
                BinaryOperator::Multiplication,
                self.math_property("PI"),
                self,
            ),
            JsGlobalConstant::MathSqrt2 => self.math_property("SQRT2"),
            JsGlobalConstant::MathLn2 => self.math_property("LN2"),
            JsGlobalConstant::MathLn10 => self.math_property("LN10"),
        }
    }

    fn math_property(&self, property: &str) -> Expression<'a> {
        Expression::new_static_member_expression(
            SPAN,
            Expression::new_identifier(SPAN, "Math", self),
            IdentifierName::new(SPAN, Ident::from_str_in(property, self), self),
            false,
            self,
        )
    }

    fn convert_to_bigint(&self, expression: Expression<'a>) -> Expression<'a> {
        Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(SPAN, "BigInt", self),
            None,
            [Argument::from(expression)],
            false,
            self,
        )
    }

    fn member_call(
        &self,
        receiver: Expression<'a>,
        method: &str,
        args: ArenaVec<'a, Argument<'a>>,
    ) -> Expression<'a> {
        Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                receiver,
                IdentifierName::new(SPAN, Ident::from_str_in(method, self), self),
                false,
                self,
            ),
            None,
            args,
            false,
            self,
        )
    }

    fn static_method_call(
        &self,
        class: &str,
        method: &str,
        args: ArenaVec<'a, Argument<'a>>,
    ) -> Expression<'a> {
        self.member_call(
            Expression::new_identifier(SPAN, Ident::from_str_in(class, self), self),
            method,
            args,
        )
    }

    fn static_math_call(&self, method: &str, arg: Expression<'a>) -> Expression<'a> {
        self.static_method_call(
            "Math",
            method,
            ArenaVec::from_array_in([Argument::from(arg)], self),
        )
    }

    pub(crate) fn compile_field_access(
        &self,
        base: &ResolvedExpression,
        field_name: &str,
    ) -> Expression<'a> {
        let base_expr = self.compile_expr(base);
        if let Ok(index) = field_name.parse::<usize>() {
            Expression::new_computed_member_expression(
                SPAN,
                base_expr,
                self.number_literal(index_number(index)),
                false,
                self,
            )
        } else {
            let output_name = field_name.to_case(Case::Camel);
            Expression::new_static_member_expression(
                SPAN,
                base_expr,
                IdentifierName::new(SPAN, Ident::from_str_in(&output_name, self), self),
                false,
                self,
            )
        }
    }

    pub(crate) fn compile_index_access(
        &self,
        base: &ResolvedExpression,
        index: &ResolvedExpression,
    ) -> Expression<'a> {
        let base_expr = self.compile_expr(base);
        if let ResolvedExpressionKind::TupleLiteral(tuple_elements) = &index.kind {
            let mut result = Expression::new_computed_member_expression(
                SPAN,
                base_expr,
                self.number_literal(0.0),
                false,
                self,
            );
            for element in tuple_elements {
                result = Expression::new_computed_member_expression(
                    SPAN,
                    result,
                    self.compile_expr(element),
                    false,
                    self,
                );
            }
            return result;
        }

        Expression::new_computed_member_expression(
            SPAN,
            base_expr,
            self.compile_expr(index),
            false,
            self,
        )
    }

    pub(crate) fn undefined_expr(&self) -> Expression<'a> {
        Expression::new_identifier(SPAN, "undefined", self)
    }

    fn throw_error(&self, message: Expression<'a>) -> Expression<'a> {
        let statement = Statement::new_throw_statement(
            SPAN,
            Expression::new_new_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Error", self),
                None,
                [Argument::from(message)],
                self,
            ),
            self,
        );
        self.expression_iife([statement])
    }

    fn compile_assert(&self, condition: Expression<'a>, message: Expression<'a>) -> Expression<'a> {
        let error = Expression::new_new_expression(
            SPAN,
            Expression::new_identifier(SPAN, "Error", self),
            None,
            [Argument::from(message)],
            self,
        );
        let statement = Statement::new_if_statement(
            SPAN,
            Expression::new_unary_expression(SPAN, UnaryOperator::LogicalNot, condition, self),
            Statement::new_throw_statement(SPAN, error, self),
            None,
            self,
        );
        self.expression_iife([statement])
    }

    fn expression_iife(
        &self,
        statements: impl oxc_allocator::IntoIn<'a, ArenaVec<'a, Statement<'a>>>,
    ) -> Expression<'a> {
        let arrow = Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::ArrowFormalParameters,
                [],
                None,
                self,
            ),
            None,
            ArrowFunctionBody::new_function_body(SPAN, [], statements, self),
            self,
        );
        Expression::new_call_expression(SPAN, arrow, None, [], false, self)
    }

    pub(crate) fn compile_tuple_struct_literal(
        &self,
        struct_id: SymbolId,
        _struct_name: &str,
        fields: &[ResolvedExpression],
        _resolved_type: &ResolvedType,
    ) -> Expression<'a> {
        let field_types: Vec<ResolvedType> = if let Some(SymbolInfo::Struct {
            fields: struct_fields,
            ..
        }) = self.module.symbol_table.get(struct_id)
        {
            struct_fields
                .iter()
                .map(|(_, resolved_type)| resolved_type.clone())
                .collect()
        } else {
            Vec::new()
        };

        let properties = ArenaVec::from_iter_in(
            fields.iter().enumerate().map(|(index, value)| {
                let expression_type = &value.resolved_type;
                let field_type = field_types.get(index);
                let field_is_bigint = field_type.is_some_and(|resolved_type| {
                    matches!(
                        resolved_type,
                        ResolvedType::Primitive(PrimitiveType::BigInt)
                    )
                });
                let is_vec_or_array = matches!(
                    expression_type,
                    ResolvedType::Generic(generic) if generic.base.name == "Vec"
                ) || matches!(expression_type, ResolvedType::Array { .. });
                let compiled_value = if is_vec_or_array
                    && let ResolvedExpressionKind::ArrayLiteral(elements) = &value.kind
                {
                    self.compile_array_literal(elements, &self.array_to_vec_type(expression_type))
                } else {
                    self.compile_expr(value)
                };
                let final_value = if field_is_bigint && !self.is_bigint_expr(&compiled_value) {
                    self.wrap_in_bigint(compiled_value)
                } else {
                    compiled_value
                };
                ObjectPropertyKind::new_object_property(
                    SPAN,
                    PropertyKind::Init,
                    PropertyKey::new_numeric_literal(
                        SPAN,
                        index_number(index),
                        None,
                        NumberBase::Decimal,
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

    fn is_bigint_expr(&self, expression: &Expression<'a>) -> bool {
        match expression {
            Expression::CallExpression(call) => {
                matches!(
                    &call.callee,
                    Expression::Identifier(identifier) if identifier.name.as_str() == "BigInt"
                )
            }
            Expression::BigIntLiteral(_) => true,
            _ => false,
        }
    }

    pub(crate) fn compile_enum_variant_literal(
        &self,
        enum_id: SymbolId,
        variant_name: &str,
        variant_kind: &EnumVariantKind,
    ) -> Expression<'a> {
        if matches!(variant_kind, EnumVariantKind::Unit)
            && let Some(SymbolInfo::Enum { variants, .. }) = self.module.symbol_table.get(enum_id)
            && variants
                .values()
                .all(|variant| matches!(variant, EnumVariant::Unit))
        {
            return Expression::new_string_literal(
                SPAN,
                Str::from_str_in(variant_name, self),
                None,
                self,
            );
        }

        let mut properties = ArenaVec::new_in(self);
        properties.push(ObjectPropertyKind::new_object_property(
            SPAN,
            PropertyKind::Init,
            PropertyKey::new_static_identifier(SPAN, "tag", self),
            Expression::new_string_literal(SPAN, Str::from_str_in(variant_name, self), None, self),
            false,
            false,
            false,
            self,
        ));

        match variant_kind {
            EnumVariantKind::Unit => {}
            EnumVariantKind::Tuple(fields) => {
                for (index, value) in fields.iter().enumerate() {
                    properties.push(ObjectPropertyKind::new_object_property(
                        SPAN,
                        PropertyKind::Init,
                        PropertyKey::new_numeric_literal(
                            SPAN,
                            index_number(index),
                            None,
                            NumberBase::Decimal,
                            self,
                        ),
                        self.compile_expr(value),
                        false,
                        false,
                        false,
                        self,
                    ));
                }
            }
            EnumVariantKind::Struct(fields) => {
                for (name, value) in fields {
                    let output_name = name.to_case(Case::Camel);
                    properties.push(ObjectPropertyKind::new_object_property(
                        SPAN,
                        PropertyKind::Init,
                        PropertyKey::new_static_identifier(
                            SPAN,
                            Ident::from_str_in(&output_name, self),
                            self,
                        ),
                        self.compile_expr(value),
                        false,
                        false,
                        false,
                        self,
                    ));
                }
            }
        }

        Expression::new_object_expression(SPAN, properties, self)
    }

    pub(crate) fn compile_range_expr(
        &self,
        start: Option<&ResolvedExpression>,
        end: Option<&ResolvedExpression>,
        inclusive: bool,
        resolved_type: &ResolvedType,
    ) -> Expression<'a> {
        let is_vec = matches!(
            resolved_type,
            ResolvedType::Generic(generic) if generic.base.name == "Vec"
        );
        let is_bigint = match resolved_type {
            ResolvedType::Slice(element)
            | ResolvedType::Array {
                element_type: element,
                ..
            } => matches!(
                element.as_ref(),
                ResolvedType::Primitive(PrimitiveType::BigInt)
            ),
            ResolvedType::Generic(generic) if generic.base.name == "Vec" => {
                generic.params.first().is_some_and(|param| {
                    matches!(
                        param,
                        crate::registry::GenericParam::Type(ResolvedType::Primitive(
                            PrimitiveType::BigInt
                        ))
                    )
                })
            }
            _ => {
                start.is_some_and(|expression| {
                    matches!(
                        expression.resolved_type,
                        ResolvedType::Primitive(PrimitiveType::BigInt)
                    )
                }) || end.is_some_and(|expression| {
                    matches!(
                        expression.resolved_type,
                        ResolvedType::Primitive(PrimitiveType::BigInt)
                    )
                })
            }
        };

        let Some(end_expression) = end else {
            if is_vec {
                self.shim_tracker().mark_used(ShimType::Vec);
                return self.static_method_call("Vec", "new", ArenaVec::new_in(self));
            }
            return Expression::new_array_expression(SPAN, [], self);
        };

        let start_expr = start.map_or_else(
            || {
                let zero = self.number_literal(0.0);
                if is_bigint {
                    self.wrap_in_bigint(zero)
                } else {
                    zero
                }
            },
            |expression| self.compile_expr(expression),
        );
        let end_expr = self.compile_expr(end_expression);

        if is_vec {
            self.shim_tracker().mark_used(ShimType::Vec);
            let method = if is_bigint { "rangeBigInt" } else { "range" };
            return self.static_method_call(
                "Vec",
                method,
                ArenaVec::from_array_in(
                    [
                        Argument::from(start_expr),
                        Argument::from(end_expr),
                        Argument::from(Expression::new_boolean_literal(SPAN, inclusive, self)),
                    ],
                    self,
                ),
            );
        }

        self.compile_array_range(start_expr, end_expr, inclusive, is_bigint)
    }

    fn compile_array_range(
        &self,
        start_expr: Expression<'a>,
        end_expr: Expression<'a>,
        inclusive: bool,
        is_bigint: bool,
    ) -> Expression<'a> {
        let difference = Expression::new_binary_expression(
            SPAN,
            end_expr,
            BinaryOperator::Subtraction,
            start_expr.clone_in(self.allocator()),
            self,
        );
        let difference = if is_bigint {
            Expression::new_call_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Number", self),
                None,
                [Argument::from(difference)],
                false,
                self,
            )
        } else {
            difference
        };
        let length = if inclusive {
            Expression::new_binary_expression(
                SPAN,
                difference,
                BinaryOperator::Addition,
                self.number_literal(1.0),
                self,
            )
        } else {
            difference
        };

        let index_expr = Expression::new_identifier(SPAN, "__i", self);
        let mapper_body = if is_bigint {
            Expression::new_binary_expression(
                SPAN,
                self.wrap_in_bigint(start_expr),
                BinaryOperator::Addition,
                self.wrap_in_bigint(index_expr),
                self,
            )
        } else {
            Expression::new_binary_expression(
                SPAN,
                start_expr,
                BinaryOperator::Addition,
                index_expr,
                self,
            )
        };
        let params = [self.range_parameter("_"), self.range_parameter("__i")];
        let mapper = Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::ArrowFormalParameters,
                params,
                None,
                self,
            ),
            None,
            ArrowFunctionBody::from(mapper_body),
            self,
        );
        let length_object = Expression::new_object_expression(
            SPAN,
            [ObjectPropertyKind::new_object_property(
                SPAN,
                PropertyKind::Init,
                PropertyKey::new_static_identifier(SPAN, "length", self),
                length,
                false,
                false,
                false,
                self,
            )],
            self,
        );

        Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Array", self),
                IdentifierName::new(SPAN, "from", self),
                false,
                self,
            ),
            None,
            [Argument::from(length_object), Argument::from(mapper)],
            false,
            self,
        )
    }

    fn range_parameter(&self, name: &str) -> FormalParameter<'a> {
        FormalParameter::new(
            SPAN,
            [],
            BindingPattern::new_binding_identifier(SPAN, Ident::from_str_in(name, self), self),
            None,
            None,
            false,
            None,
            false,
            false,
            self,
        )
    }

    fn wrap_in_bigint(&self, expression: Expression<'a>) -> Expression<'a> {
        self.convert_to_bigint(expression)
    }

    fn array_to_vec_type(&self, resolved_type: &ResolvedType) -> ResolvedType {
        use crate::registry::{GenericParam, GenericType, NamedType};

        match resolved_type {
            ResolvedType::Array { element_type, .. } => {
                let inner = self.array_to_vec_type(element_type);
                ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: String::from("Vec"),
                        id: SymbolId::stdlib_placeholder(),
                        module: self.module.id,
                    }),
                    params: vec![GenericParam::Type(inner)],
                })
            }
            ResolvedType::Generic(generic) if generic.base.name == "Vec" => resolved_type.clone(),
            _ => resolved_type.clone(),
        }
    }
}
