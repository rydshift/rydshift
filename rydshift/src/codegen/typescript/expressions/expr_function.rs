use super::TsCodegen;
use crate::codegen::Codegen;
use crate::registry::{ResolvedType, SymbolInfo};
use crate::semantic::{ResolvedExpression, ResolvedExpressionKind};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    CallExpr, Callee, Expr, ExprOrSpread, Ident, IdentName, MemberExpr, MemberProp,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_function_call(
        &self,
        function_id: crate::registry::SymbolId,
        args: &[ResolvedExpression],
    ) -> Expr {
        // Get function info including parameter types
        let (func_name, owner_type, param_types, is_function_value) =
            if let Some(info) = self.module.symbol_table.get(function_id) {
                match info {
                    SymbolInfo::Function {
                        name,
                        owner_type,
                        signature,
                        ..
                    } => {
                        let escaped_name = self.escape_reserved_word(name);
                        (
                            escaped_name,
                            owner_type.clone(),
                            signature.param_types.clone(),
                            false,
                        )
                    }
                    SymbolInfo::Variable {
                        name,
                        ty: ResolvedType::Function(signature),
                    } => (name.clone(), None, signature.param_types.clone(), true),
                    _ => ("unknownFunction".to_string(), None, vec![], false),
                }
            } else {
                ("unknownFunction".to_string(), None, vec![], false)
            };

        // If the function belongs to a type (impl method), generate Namespace.method()
        let callee = if is_function_value {
            Callee::Expr(Box::new(Expr::Ident(Ident::new(
                func_name.to_case(Case::Camel).into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))))
        } else if let Some(type_name) = owner_type {
            // Generate: TypeName.methodName
            Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    type_name.into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new(func_name.into(), DUMMY_SP)),
            })))
        } else {
            // Standalone function - just use the name
            Callee::Expr(Box::new(Expr::Ident(Ident::new(
                func_name.to_case(Case::Camel).into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))))
        };

        // Compile args, wrapping array literals in Vec.from() when parameter expects Vec
        let compiled_args: Vec<ExprOrSpread> = args
            .iter()
            .enumerate()
            .map(|(i, arg)| {
                let compiled = self.compile_arg_with_expected_type(arg, param_types.get(i));
                ExprOrSpread {
                    spread: None,
                    expr: Box::new(compiled),
                }
            })
            .collect();

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee,
            args: compiled_args,
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Compile a call where the callee is an arbitrary expression of function
    /// type — a closure variable, a returned closure, a struct field holding a
    /// function, `(|x| x + 1)(5)`, etc. The callee is compiled as a normal
    /// expression and invoked directly: `<callee>(args...)`. There's no
    /// `Namespace.method` rewrite because there's no owning type.
    pub(crate) fn compile_dynamic_call(
        &self,
        callee: &ResolvedExpression,
        args: &[ResolvedExpression],
    ) -> Expr {
        // Pull param types out of the callee's resolved type for argument
        // coercion (e.g. Vec → slice). Falls back to no hints if Unknown.
        let param_types: Vec<ResolvedType> = match &callee.resolved_type {
            ResolvedType::Function(sig) => sig.param_types.clone(),
            _ => vec![],
        };

        let compiled_callee = self.compile_expr(callee);
        let compiled_args: Vec<ExprOrSpread> = args
            .iter()
            .enumerate()
            .map(|(i, arg)| ExprOrSpread {
                spread: None,
                expr: Box::new(self.compile_arg_with_expected_type(arg, param_types.get(i))),
            })
            .collect();

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(compiled_callee)),
            args: compiled_args,
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Compile an argument, wrapping array literals in Vec.from() or Slice.from() as needed
    pub(crate) fn compile_arg_with_expected_type(
        &self,
        arg: &ResolvedExpression,
        expected_type: Option<&ResolvedType>,
    ) -> Expr {
        // Check if expected type is a slice type
        let expects_slice = expected_type.is_some_and(|t| {
            matches!(t, ResolvedType::Slice(_)) ||
            matches!(t, ResolvedType::Reference(r) if matches!(r.element_type.as_ref(), ResolvedType::Slice(_)))
        });

        // Check if arg type is Vec<T> (possibly wrapped in a reference)
        // Also check the inner expression if this is a Reference expression,
        // since Rust's deref coercion may have typed &vec as &[T] even though
        // the underlying variable is still a Vec
        let arg_is_vec = match &arg.resolved_type {
            ResolvedType::Generic(g) if g.base.name == "Vec" => true,
            ResolvedType::Reference(r) => {
                // Check the reference element type
                if matches!(r.element_type.as_ref(), ResolvedType::Generic(g) if g.base.name == "Vec")
                {
                    true
                } else if let ResolvedExpressionKind::Reference { expression, .. } = &arg.kind {
                    // Even if the type is &[T] due to coercion, check if the inner expression is a Vec
                    // or if the inner expression is a variable whose declared type is Vec
                    let inner_is_vec = matches!(&expression.resolved_type, ResolvedType::Generic(g) if g.base.name == "Vec");
                    if inner_is_vec {
                        true
                    } else if let ResolvedExpressionKind::Variable(var_id) = &expression.kind {
                        // Look up the variable's declared type
                        if let Some(SymbolInfo::Variable { ty, .. }) =
                            self.module.symbol_table.get(*var_id)
                        {
                            matches!(ty, ResolvedType::Generic(g) if g.base.name == "Vec")
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            _ => false,
        };

        // If passing Vec to Slice parameter, insert .asSlice() conversion
        if expects_slice && arg_is_vec {
            let compiled = self.compile_expr(arg);
            return Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(compiled),
                    prop: MemberProp::Ident(IdentName::new("asSlice".into(), DUMMY_SP)),
                }))),
                args: vec![],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            });
        }

        // Extract array elements from `[1,2,3]` or `&[1,2,3]`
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

        // If we have array elements and an expected type, wrap appropriately
        if let (Some(elements), Some(expected)) = (array_elements, expected_type) {
            // Check if expected type is Vec<T>
            if let ResolvedType::Generic(g) = expected
                && g.base.name == "Vec"
            {
                return self.compile_array_literal(elements, expected);
            }
            // Check if expected type is &[T] (reference to slice)
            if let ResolvedType::Reference(r) = expected
                && let ResolvedType::Slice(elem_type) = r.element_type.as_ref()
            {
                return self.wrap_in_slice_from(elements, elem_type);
            }
            // Check if expected type is [T] (slice)
            if let ResolvedType::Slice(elem_type) = expected {
                return self.wrap_in_slice_from(elements, elem_type);
            }
        }
        self.compile_expr(arg)
    }

    /// Wrap array elements in Slice.from<T>([...])
    fn wrap_in_slice_from(
        &self,
        elements: &[ResolvedExpression],
        elem_type: &ResolvedType,
    ) -> Expr {
        use crate::codegen::typescript::shim_tracker::ShimType;
        use crate::codegen::typescript::types::TypeCompiler;
        use swc_core::ecma::ast::{ArrayLit, TsTypeParamInstantiation};

        self.shim_tracker().mark_used(ShimType::Slice);

        // Compile elements
        let elems: Vec<Option<ExprOrSpread>> = elements
            .iter()
            .map(|e| {
                Some(ExprOrSpread {
                    spread: None,
                    expr: Box::new(self.compile_expr(e)),
                })
            })
            .collect();

        let array_expr = Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems,
        });

        // Generate Slice.from<T>([...])
        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let elem_ts_type = type_compiler.compile(elem_type);

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    "Slice".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new("from".into(), DUMMY_SP)),
            }))),
            args: vec![ExprOrSpread {
                spread: None,
                expr: Box::new(array_expr),
            }],
            type_args: Some(Box::new(TsTypeParamInstantiation {
                span: DUMMY_SP,
                params: vec![Box::new(elem_ts_type)],
            })),
            ctxt: SyntaxContext::empty(),
        })
    }
}
