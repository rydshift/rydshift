use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::codegen::typescript::types::TypeCompiler;
use crate::semantic::{ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral};
use convert_case::{Case, Casing};
use oxc_allocator::{CloneIn, GetAllocator, Vec as ArenaVec};
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, ArrowFunctionBody, BinaryOperator, BindingPattern,
    Expression, FormalParameter, FormalParameterKind, FormalParameters, Ident, Statement, Str,
    TSType, TSTypeParameterInstantiation, TemplateElement, TemplateElementValue,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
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
                let elements = ArenaVec::from_iter_in(
                    args.iter()
                        .map(|expr| ArrayExpressionElement::from(self.compile_expr(expr))),
                    self,
                );
                let element_type = if let Some(first) = args.first()
                    && first.resolved_type != crate::registry::ResolvedType::Unknown
                {
                    TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker())
                        .compile(&first.resolved_type)
                } else {
                    TSType::new_ts_unknown_keyword(SPAN, self)
                };
                self.static_method_call(
                    "Vec",
                    "from",
                    ArenaVec::from_iter_in(
                        [Argument::from(Expression::new_array_expression(
                            SPAN, elements, self,
                        ))],
                        self,
                    ),
                    Some(TSTypeParameterInstantiation::boxed(
                        SPAN,
                        [element_type],
                        self,
                    )),
                )
            }
            "println" | "print" => {
                let argument = format_string.map_or_else(
                    || {
                        args.first().map_or_else(
                            || Expression::new_string_literal(SPAN, "", None, self),
                            |first| self.compile_expr(first),
                        )
                    },
                    |format| self.compile_format_string(format, args),
                );
                self.console_call("log", argument)
            }
            "eprintln" | "eprint" => {
                let argument = format_string.map_or_else(
                    || {
                        args.first().map_or_else(
                            || Expression::new_string_literal(SPAN, "", None, self),
                            |first| self.compile_expr(first),
                        )
                    },
                    |format| self.compile_format_string(format, args),
                );
                self.console_call("error", argument)
            }
            "panic" => self.throw_error(format_string.map_or_else(
                || Expression::new_string_literal(SPAN, "panic!", None, self),
                |format| self.compile_format_string(format, args),
            )),
            "unreachable" => self.throw_error(format_string.map_or_else(
                || Expression::new_string_literal(SPAN, "unreachable code reached", None, self),
                |format| self.compile_format_string(format, args),
            )),
            "todo" => self.throw_error(format_string.map_or_else(
                || Expression::new_string_literal(SPAN, "not yet implemented", None, self),
                |format| self.compile_format_string(format, args),
            )),
            "unimplemented" => self.throw_error(format_string.map_or_else(
                || Expression::new_string_literal(SPAN, "not implemented", None, self),
                |format| self.compile_format_string(format, args),
            )),
            "assert" | "debug_assert" => {
                let Some(first) = args.first() else {
                    return self.undefined_expr();
                };
                if matches!(
                    &first.kind,
                    ResolvedExpressionKind::Literal(ResolvedLiteral::Bool(true))
                ) {
                    return self.undefined_expr();
                }
                self.compile_assert(
                    self.compile_expr(first),
                    args.get(1).map_or_else(
                        || Expression::new_string_literal(SPAN, "assertion failed", None, self),
                        |message| self.compile_expr(message),
                    ),
                )
            }
            "assert_eq" | "debug_assert_eq" => {
                let (Some(left), Some(right)) = (args.first(), args.get(1)) else {
                    return self.undefined_expr();
                };
                self.compile_assert(
                    Expression::new_binary_expression(
                        SPAN,
                        self.compile_expr(left),
                        BinaryOperator::StrictEquality,
                        self.compile_expr(right),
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
                let (Some(left), Some(right)) = (args.first(), args.get(1)) else {
                    return self.undefined_expr();
                };
                self.compile_assert(
                    Expression::new_binary_expression(
                        SPAN,
                        self.compile_expr(left),
                        BinaryOperator::StrictInequality,
                        self.compile_expr(right),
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
                let Some(first) = args.first() else {
                    return self.undefined_expr();
                };
                let parameter = FormalParameter::new(
                    SPAN,
                    [],
                    BindingPattern::new_binding_identifier(SPAN, "__dbg", self),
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
                                    Expression::new_identifier(SPAN, "__dbg", self),
                                ),
                                self,
                            ),
                            Statement::new_return_statement(
                                SPAN,
                                Some(Expression::new_identifier(SPAN, "__dbg", self)),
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
                    [Argument::from(self.compile_expr(first))],
                    false,
                    self,
                )
            }
            _ => self.undefined_expr(),
        }
    }

    fn compile_format_macro(
        &self,
        format_string: Option<&str>,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        let Some(format) = format_string else {
            let mut compiled = args.iter().map(|arg| self.compile_expr(arg));
            let Some(first) = compiled.next() else {
                return Expression::new_string_literal(SPAN, "", None, self);
            };
            return compiled.fold(first, |left, right| {
                Expression::new_binary_expression(SPAN, left, BinaryOperator::Addition, right, self)
            });
        };
        self.compile_format_string(format, args)
    }

    fn compile_format_string(&self, format: &str, args: &[ResolvedExpression]) -> Expression<'a> {
        let mut quasis = ArenaVec::new_in(self);
        let mut expressions = ArenaVec::new_in(self);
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
                let quasi_text = Str::from_str_in(&current_text, self);
                quasis.push(TemplateElement::new(
                    SPAN,
                    TemplateElementValue {
                        raw: quasi_text,
                        cooked: Some(quasi_text),
                    },
                    false,
                    self,
                ));
                current_text.clear();
                let (index_or_name, format_specifier) = placeholder
                    .split_once(':')
                    .map_or((placeholder.as_str(), None), |(index, specifier)| {
                        (index, Some(specifier))
                    });
                let base = if index_or_name.is_empty() {
                    let expression = args
                        .get(argument_index)
                        .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg));
                    argument_index += 1;
                    expression
                } else if let Ok(index) = index_or_name.parse::<usize>() {
                    args.get(index)
                        .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg))
                } else {
                    Expression::new_identifier(
                        SPAN,
                        Ident::from_str_in(&index_or_name.to_case(Case::Camel), self),
                        self,
                    )
                };
                expressions.push(
                    if format_specifier.is_some_and(|specifier| specifier.contains('?')) {
                        self.wrap_in_debug_format(base)
                    } else {
                        base
                    },
                );
            } else if character == '}' && chars.peek() == Some(&'}') {
                chars.next();
                current_text.push('}');
            } else {
                current_text.push(character);
            }
        }

        let final_text = Str::from_str_in(&current_text, self);
        quasis.push(TemplateElement::new(
            SPAN,
            TemplateElementValue {
                raw: final_text,
                cooked: Some(final_text),
            },
            true,
            self,
        ));
        if expressions.is_empty() {
            return Expression::new_string_literal(SPAN, final_text, None, self);
        }
        Expression::new_template_literal(SPAN, quasis, expressions, self)
    }

    fn console_call(&self, method: &str, arg: Expression<'a>) -> Expression<'a> {
        self.member_call(
            Expression::new_identifier(SPAN, "console", self),
            method,
            ArenaVec::from_iter_in([Argument::from(arg)], self),
        )
    }

    fn wrap_in_debug_format(&self, expr: Expression<'a>) -> Expression<'a> {
        let array_check_expr = expr.clone_in(self.allocator());
        let join_expr = expr.clone_in(self.allocator());
        Expression::new_conditional_expression(
            SPAN,
            self.static_method_call(
                "Array",
                "isArray",
                ArenaVec::from_iter_in([Argument::from(array_check_expr)], self),
                None,
            ),
            self.member_call(
                join_expr,
                "join",
                ArenaVec::from_iter_in(
                    [Argument::from(Expression::new_string_literal(
                        SPAN, ",", None, self,
                    ))],
                    self,
                ),
            ),
            expr,
            self,
        )
    }
}
