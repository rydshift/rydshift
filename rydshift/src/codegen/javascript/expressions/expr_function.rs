use super::JsCodegen;
use crate::codegen::Codegen;
use crate::registry::{ResolvedType, SymbolInfo};
use crate::semantic::{ResolvedExpression, ResolvedExpressionKind};
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{Argument, ArrayExpressionElement, Expression, Ident, IdentifierName};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_function_call(
        &self,
        function_id: crate::registry::SymbolId,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        let (function_name, owner_type, param_types) = if let Some(SymbolInfo::Function {
            name,
            owner_type,
            signature,
            ..
        }) =
            self.module.symbol_table.get(function_id)
        {
            (
                self.escape_reserved_word(&name.to_case(Case::Camel)),
                owner_type.clone(),
                signature.param_types.clone(),
            )
        } else {
            (String::from("unknownFunction"), None, Vec::new())
        };

        let callee = if let Some(type_name) = owner_type {
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, Ident::from_str_in(&type_name, self), self),
                IdentifierName::new(SPAN, Ident::from_str_in(&function_name, self), self),
                false,
                self,
            )
        } else {
            Expression::new_identifier(
                SPAN,
                Ident::from_str_in(&function_name.to_case(Case::Camel), self),
                self,
            )
        };

        let compiled_args = ArenaVec::from_iter_in(
            args.iter().enumerate().map(|(index, arg)| {
                Argument::from(self.compile_arg_with_expected_type(arg, param_types.get(index)))
            }),
            self,
        );
        Expression::new_call_expression(SPAN, callee, None, compiled_args, false, self)
    }

    /// Compile a call whose callee is an arbitrary function-valued expression.
    pub(crate) fn compile_dynamic_call(
        &self,
        callee: &ResolvedExpression,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        let param_types = match &callee.resolved_type {
            ResolvedType::Function(signature) => signature.param_types.clone(),
            _ => Vec::new(),
        };
        let compiled_args = ArenaVec::from_iter_in(
            args.iter().enumerate().map(|(index, arg)| {
                Argument::from(self.compile_arg_with_expected_type(arg, param_types.get(index)))
            }),
            self,
        );
        Expression::new_call_expression(
            SPAN,
            self.compile_expr(callee),
            None,
            compiled_args,
            false,
            self,
        )
    }

    /// Compile an argument, wrapping array literals in Vec.from() or Slice.from() as needed.
    pub(crate) fn compile_arg_with_expected_type(
        &self,
        arg: &ResolvedExpression,
        expected_type: Option<&ResolvedType>,
    ) -> Expression<'a> {
        let expects_slice = expected_type.is_some_and(|resolved_type| {
            matches!(resolved_type, ResolvedType::Slice(_))
                || matches!(resolved_type, ResolvedType::Reference(reference) if matches!(reference.element_type.as_ref(), ResolvedType::Slice(_)))
        });

        let arg_is_vec = match &arg.resolved_type {
            ResolvedType::Generic(generic) if generic.base.name == "Vec" => true,
            ResolvedType::Reference(reference) => {
                if matches!(reference.element_type.as_ref(), ResolvedType::Generic(generic) if generic.base.name == "Vec")
                {
                    true
                } else if let ResolvedExpressionKind::Reference { expression, .. } = &arg.kind {
                    if matches!(&expression.resolved_type, ResolvedType::Generic(generic) if generic.base.name == "Vec")
                    {
                        true
                    } else if let ResolvedExpressionKind::Variable(variable_id) = &expression.kind {
                        self.module
                            .symbol_table
                            .get(*variable_id)
                            .is_some_and(|info| matches!(info, SymbolInfo::Variable { ty: ResolvedType::Generic(generic), .. } if generic.base.name == "Vec"))
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            _ => false,
        };

        if expects_slice && arg_is_vec {
            return Expression::new_call_expression(
                SPAN,
                Expression::new_static_member_expression(
                    SPAN,
                    self.compile_expr(arg),
                    IdentifierName::new(SPAN, "asSlice", self),
                    false,
                    self,
                ),
                None,
                [],
                false,
                self,
            );
        }

        let array_elements = match &arg.kind {
            ResolvedExpressionKind::ArrayLiteral(elements) => Some(elements.as_slice()),
            ResolvedExpressionKind::Reference { expression, .. } => {
                if let ResolvedExpressionKind::ArrayLiteral(elements) = &expression.kind {
                    Some(elements.as_slice())
                } else {
                    None
                }
            }
            _ => None,
        };

        if let (Some(elements), Some(expected)) = (array_elements, expected_type) {
            if let ResolvedType::Generic(generic) = expected
                && generic.base.name == "Vec"
            {
                return self.compile_array_literal(elements, expected);
            }
            if let ResolvedType::Reference(reference) = expected
                && let ResolvedType::Slice(element_type) = reference.element_type.as_ref()
            {
                return self.wrap_in_slice_from(elements, element_type);
            }
            if let ResolvedType::Slice(element_type) = expected {
                return self.wrap_in_slice_from(elements, element_type);
            }
        }
        self.compile_expr(arg)
    }

    fn wrap_in_slice_from(
        &self,
        elements: &[ResolvedExpression],
        _element_type: &ResolvedType,
    ) -> Expression<'a> {
        use crate::codegen::javascript::shim_tracker::ShimType;

        self.shim_tracker().mark_used(ShimType::Slice);
        let array = Expression::new_array_expression(
            SPAN,
            ArenaVec::from_iter_in(
                elements
                    .iter()
                    .map(|element| ArrayExpressionElement::from(self.compile_expr(element))),
                self,
            ),
            self,
        );
        Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Slice", self),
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
}
