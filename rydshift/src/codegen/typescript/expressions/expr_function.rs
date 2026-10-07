use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{ResolvedType, SymbolInfo};
use crate::semantic::{ResolvedExpression, ResolvedExpressionKind};
use convert_case::{Case, Casing};
use oxc_allocator::{GetAllocator, Vec as ArenaVec};
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, Expression, Ident, IdentifierName,
    TSTypeParameterInstantiation,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_function_call(
        &self,
        function_id: crate::registry::SymbolId,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        let (function_name, owner_type, param_types, is_function_value) =
            self.module.symbol_table.get(function_id).map_or_else(
                || ("unknownFunction".to_string(), None, Vec::new(), false),
                |info| match info {
                    SymbolInfo::Function {
                        name,
                        owner_type,
                        signature,
                        ..
                    } => (
                        self.escape_reserved_word(name),
                        owner_type.clone(),
                        signature.param_types.clone(),
                        false,
                    ),
                    SymbolInfo::Variable {
                        name,
                        ty: ResolvedType::Function(signature),
                    } => (name.clone(), None, signature.param_types.clone(), true),
                    _ => ("unknownFunction".to_string(), None, Vec::new(), false),
                },
            );

        let callee = if is_function_value {
            Expression::new_identifier(
                SPAN,
                Ident::from_str_in(&function_name.to_case(Case::Camel), self),
                self,
            )
        } else if let Some(type_name) = owner_type {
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

    /// Compile a call whose callee is an arbitrary expression of function type.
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

    pub(crate) fn compile_arg_with_expected_type(
        &self,
        arg: &ResolvedExpression,
        expected_type: Option<&ResolvedType>,
    ) -> Expression<'a> {
        let expects_slice = expected_type.is_some_and(|expected| {
            matches!(expected, ResolvedType::Slice(_))
                || matches!(expected, ResolvedType::Reference(reference) if matches!(reference.element_type.as_ref(), ResolvedType::Slice(_)))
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
                        matches!(
                            self.module.symbol_table.get(*variable_id),
                            Some(SymbolInfo::Variable { ty: ResolvedType::Generic(generic), .. })
                                if generic.base.name == "Vec"
                        )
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
            return self.member_call(self.compile_expr(arg), "asSlice", ArenaVec::new_in(self));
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
        element_type: &ResolvedType,
    ) -> Expression<'a> {
        self.shim_tracker().mark_used(ShimType::Slice);
        let array_elements = ArenaVec::from_iter_in(
            elements
                .iter()
                .map(|element| ArrayExpressionElement::from(self.compile_expr(element))),
            self,
        );
        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        self.static_method_call(
            "Slice",
            "from",
            ArenaVec::from_iter_in(
                [Argument::from(Expression::new_array_expression(
                    SPAN,
                    array_elements,
                    self,
                ))],
                self,
            ),
            Some(TSTypeParameterInstantiation::boxed(
                SPAN,
                [type_compiler.compile(element_type)],
                self,
            )),
        )
    }
}
