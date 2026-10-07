use super::JsCodegen;
use crate::codegen::Codegen;
use crate::codegen::javascript::shim_tracker::ShimType;
use crate::semantic::{ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, ArrowFunctionBody, BinaryOperator, BindingPattern,
    Expression, FormalParameter, FormalParameterKind, FormalParameters, Ident, IdentifierName,
    NumberBase, Statement, Str, TemplateElement, TemplateElementValue,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_macro_call(
        &self,
        name: &str,
        format_string: Option<&str>,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        match name {
            "format" => self.compile_format_macro(format_string, args),
            "vec" => {
                self.shim_tracker().mark_used(ShimType::Vec);
                let array = Expression::new_array_expression(
                    SPAN,
                    ArenaVec::from_iter_in(
                        args.iter()
                            .map(|arg| ArrayExpressionElement::from(self.compile_expr(arg))),
                        self,
                    ),
                    self,
                );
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
                    [Argument::from(array)],
                    false,
                    self,
                )
            }
            "println" | "print" => {
                let argument = self.macro_message(format_string, args, "");
                self.console_call("log", argument)
            }
            "eprintln" | "eprint" => {
                let argument = self.macro_message(format_string, args, "");
                self.console_call("error", argument)
            }
            "panic" => self.throw_error(self.macro_message(format_string, args, "panic!")),
            "unreachable" => self.throw_error(self.macro_message(
                format_string,
                args,
                "unreachable code reached",
            )),
            "todo" => {
                self.throw_error(self.macro_message(format_string, args, "not yet implemented"))
            }
            "unimplemented" => {
                self.throw_error(self.macro_message(format_string, args, "not implemented"))
            }
            "assert" | "debug_assert" => {
                let Some(condition_arg) = args.first() else {
                    return self.undefined_expr();
                };
                if matches!(
                    &condition_arg.kind,
                    ResolvedExpressionKind::Literal(ResolvedLiteral::Bool(true))
                ) {
                    return self.undefined_expr();
                }
                let message = args.get(1).map_or_else(
                    || Expression::new_string_literal(SPAN, "assertion failed", None, self),
                    |message_arg| self.compile_expr(message_arg),
                );
                self.compile_assert(self.compile_expr(condition_arg), message)
            }
            "assert_eq" | "debug_assert_eq" => {
                let (Some(left_arg), Some(right_arg)) = (args.first(), args.get(1)) else {
                    return self.undefined_expr();
                };
                self.compile_assert(
                    Expression::new_binary_expression(
                        SPAN,
                        self.compile_expr(left_arg),
                        BinaryOperator::StrictEquality,
                        self.compile_expr(right_arg),
                        self,
                    ),
                    Expression::new_string_literal(
                        SPAN,
                        "assertion failed: values are not equal",
                        None,
                        self,
                    ),
                )
            }
            "assert_ne" | "debug_assert_ne" => {
                let (Some(left_arg), Some(right_arg)) = (args.first(), args.get(1)) else {
                    return self.undefined_expr();
                };
                self.compile_assert(
                    Expression::new_binary_expression(
                        SPAN,
                        self.compile_expr(left_arg),
                        BinaryOperator::StrictInequality,
                        self.compile_expr(right_arg),
                        self,
                    ),
                    Expression::new_string_literal(
                        SPAN,
                        "assertion failed: values are equal",
                        None,
                        self,
                    ),
                )
            }
            "dbg" => {
                let Some(arg) = args.first() else {
                    return self.undefined_expr();
                };
                let parameter_name = Ident::from_str_in("__dbg", self);
                let parameter = FormalParameter::new(
                    SPAN,
                    [],
                    BindingPattern::new_binding_identifier(SPAN, parameter_name, self),
                    None,
                    None,
                    false,
                    None,
                    false,
                    false,
                    self,
                );
                let arrow = Expression::new_arrow_function_expression(
                    SPAN,
                    false,
                    None,
                    FormalParameters::boxed(
                        SPAN,
                        FormalParameterKind::ArrowFormalParameters,
                        [parameter],
                        None,
                        self,
                    ),
                    None,
                    ArrowFunctionBody::new_function_body(
                        SPAN,
                        [],
                        [
                            Statement::new_expression_statement(
                                SPAN,
                                self.console_call(
                                    "log",
                                    Expression::new_identifier(SPAN, parameter_name, self),
                                ),
                                self,
                            ),
                            Statement::new_return_statement(
                                SPAN,
                                Some(Expression::new_identifier(SPAN, parameter_name, self)),
                                self,
                            ),
                        ],
                        self,
                    ),
                    self,
                );
                Expression::new_call_expression(
                    SPAN,
                    arrow,
                    None,
                    [Argument::from(self.compile_expr(arg))],
                    false,
                    self,
                )
            }
            _ => self.undefined_expr(),
        }
    }

    fn macro_message(
        &self,
        format_string: Option<&str>,
        args: &[ResolvedExpression],
        fallback: &str,
    ) -> Expression<'a> {
        if let Some(format) = format_string {
            self.compile_format_string(format, args)
        } else if fallback.is_empty() {
            args.first().map_or_else(
                || Expression::new_string_literal(SPAN, "", None, self),
                |arg| self.compile_expr(arg),
            )
        } else {
            Expression::new_string_literal(SPAN, Str::from_str_in(fallback, self), None, self)
        }
    }

    fn compile_format_macro(
        &self,
        format_string: Option<&str>,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        if let Some(format) = format_string {
            return self.compile_format_string(format, args);
        }
        let Some(first) = args.first() else {
            return Expression::new_string_literal(SPAN, "", None, self);
        };
        let mut result = self.compile_expr(first);
        for arg in args.iter().skip(1) {
            result = Expression::new_binary_expression(
                SPAN,
                result,
                BinaryOperator::Addition,
                self.compile_expr(arg),
                self,
            );
        }
        result
    }

    fn compile_format_string(&self, format: &str, args: &[ResolvedExpression]) -> Expression<'a> {
        let mut quasis = Vec::new();
        let mut expressions = Vec::new();
        let mut current_text = String::new();
        let mut chars = format.chars().peekable();
        let mut argument_index = 0;

        while let Some(character) = chars.next() {
            if character == '{' {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    current_text.push('{');
                    continue;
                }
                let mut placeholder = String::new();
                for placeholder_character in chars.by_ref() {
                    if placeholder_character == '}' {
                        break;
                    }
                    placeholder.push(placeholder_character);
                }
                quasis.push(self.template_element(&current_text, false));
                current_text.clear();

                let (argument_specifier, format_specifier) = placeholder
                    .split_once(':')
                    .map_or((placeholder.as_str(), None), |(argument, specifier)| {
                        (argument, Some(specifier))
                    });
                let base_expression = if argument_specifier.is_empty() {
                    let expression = args
                        .get(argument_index)
                        .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg));
                    argument_index += 1;
                    expression
                } else if let Ok(index) = argument_specifier.parse::<usize>() {
                    args.get(index)
                        .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg))
                } else {
                    Expression::new_identifier(
                        SPAN,
                        Ident::from_str_in(&argument_specifier.to_case(Case::Camel), self),
                        self,
                    )
                };
                expressions.push(self.apply_format_specifier(base_expression, format_specifier));
            } else if character == '}' && chars.peek() == Some(&'}') {
                chars.next();
                current_text.push('}');
            } else {
                current_text.push(character);
            }
        }
        quasis.push(self.template_element(&current_text, true));

        if expressions.is_empty() {
            return Expression::new_string_literal(
                SPAN,
                Str::from_str_in(&current_text, self),
                None,
                self,
            );
        }
        Expression::new_template_literal(
            SPAN,
            ArenaVec::from_iter_in(quasis, self),
            ArenaVec::from_iter_in(expressions, self),
            self,
        )
    }

    fn template_element(&self, text: &str, tail: bool) -> TemplateElement<'a> {
        let value = Str::from_str_in(text, self);
        TemplateElement::new(
            SPAN,
            TemplateElementValue {
                raw: value,
                cooked: Some(value),
            },
            tail,
            self,
        )
    }

    fn apply_format_specifier(
        &self,
        expression: Expression<'a>,
        format_specifier: Option<&str>,
    ) -> Expression<'a> {
        let Some(specifier) = format_specifier else {
            return expression;
        };
        match specifier {
            "?" | "#?" => Expression::new_conditional_expression(
                SPAN,
                Expression::new_call_expression(
                    SPAN,
                    Expression::new_static_member_expression(
                        SPAN,
                        Expression::new_identifier(SPAN, "Array", self),
                        IdentifierName::new(SPAN, "isArray", self),
                        false,
                        self,
                    ),
                    None,
                    [Argument::from(expression.clone_in(self.allocator()))],
                    false,
                    self,
                ),
                Expression::new_call_expression(
                    SPAN,
                    Expression::new_static_member_expression(
                        SPAN,
                        expression.clone_in(self.allocator()),
                        IdentifierName::new(SPAN, "join", self),
                        false,
                        self,
                    ),
                    None,
                    [Argument::from(Expression::new_string_literal(
                        SPAN, ",", None, self,
                    ))],
                    false,
                    self,
                ),
                expression,
                self,
            ),
            _ => {
                let Some(precision_text) = specifier.strip_prefix('.') else {
                    return expression;
                };
                let precision = precision_text.parse::<u32>().unwrap_or(2);
                Expression::new_call_expression(
                    SPAN,
                    Expression::new_static_member_expression(
                        SPAN,
                        expression,
                        IdentifierName::new(SPAN, "toFixed", self),
                        false,
                        self,
                    ),
                    None,
                    [Argument::from(Expression::new_numeric_literal(
                        SPAN,
                        f64::from(precision),
                        None,
                        NumberBase::Decimal,
                        self,
                    ))],
                    false,
                    self,
                )
            }
        }
    }

    fn console_call(&self, method: &str, arg: Expression<'a>) -> Expression<'a> {
        Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, "console", self),
                IdentifierName::new(SPAN, Ident::from_str_in(method, self), self),
                false,
                self,
            ),
            None,
            [Argument::from(arg)],
            false,
            self,
        )
    }
}
