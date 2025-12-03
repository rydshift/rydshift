use super::TsCodegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::codegen::typescript::types::TypeCompiler;
use crate::semantic::{
    GenericParam, PrimitiveType, ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral,
    ResolvedType, SymbolId, SymbolInfo,
};
use convert_case::{Case, Casing};
use std::collections::HashMap;
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{
    ArrayLit, CallExpr, Callee, Expr, ExprOrSpread, Ident, IdentName, Lit, MemberExpr, MemberProp,
    Number, ObjectLit, PropOrSpread, Str, TsTypeParamInstantiation,
};

impl<'a, 'id> TsCodegen<'a, 'id> {
    pub(crate) fn compile_literal(
        &self,
        lit: &ResolvedLiteral,
        ty: Option<&ResolvedType<'id>>,
    ) -> Expr {
        match lit {
            ResolvedLiteral::String(s) => Expr::Lit(Lit::Str(Str {
                span: DUMMY_SP,
                value: s.clone().into(),
                raw: None,
            })),
            ResolvedLiteral::Char(c) => Expr::Lit(Lit::Str(Str {
                span: DUMMY_SP,
                value: c.to_string().into(),
                raw: None,
            })),
            ResolvedLiteral::Number(n) => {
                // Check type hint first
                if let Some(ResolvedType::Primitive(PrimitiveType::BigInt)) = ty {
                    return Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                            "BigInt".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )))),
                        args: vec![ExprOrSpread {
                            spread: None,
                            expr: Box::new(Expr::Lit(Lit::Str(Str {
                                span: DUMMY_SP,
                                value: n.clone().into(),
                                raw: None,
                            }))),
                        }],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
                    });
                }

                // Check for potential precision loss
                let is_integer = !n.contains('.') && !n.contains('e') && !n.contains('E');
                if is_integer {
                    let needs_bigint = if let Ok(val) = n.parse::<i64>() {
                        val.abs() > 9007199254740991 // MAX_SAFE_INTEGER
                    } else {
                        true // Too big for i64, definitely needs BigInt
                    };

                    if needs_bigint {
                        return Expr::Call(CallExpr {
                            span: DUMMY_SP,
                            callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                                "BigInt".into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            )))),
                            args: vec![ExprOrSpread {
                                spread: None,
                                expr: Box::new(Expr::Lit(Lit::Str(Str {
                                    span: DUMMY_SP,
                                    value: n.clone().into(),
                                    raw: None,
                                }))),
                            }],
                            type_args: None,
                            ctxt: SyntaxContext::empty(),
                        });
                    }
                }

                let value: f64 = n.parse().unwrap_or(0.0);
                Expr::Lit(Lit::Num(Number {
                    span: DUMMY_SP,
                    value,
                    raw: Some(n.clone().into()),
                }))
            }
            ResolvedLiteral::BigInt(n) => {
                // For BigInt, use BigInt() constructor
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                        "BigInt".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    )))),
                    args: vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(Expr::Lit(Lit::Str(Str {
                            span: DUMMY_SP,
                            value: n.clone().into(),
                            raw: None,
                        }))),
                    }],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }
            ResolvedLiteral::Bool(b) => Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                span: DUMMY_SP,
                value: *b,
            })),
            ResolvedLiteral::Unit => self.undefined_expr(),
            ResolvedLiteral::Null => Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP })),
        }
    }

    /// Check if a ResolvedType is Vec and return the element type if so
    fn get_vec_element_type<'b>(&self, ty: &'b ResolvedType<'id>) -> Option<&'b ResolvedType<'id>> {
        match ty {
            ResolvedType::Generic(generic) => {
                if generic.base.name == "Vec" {
                    // Get the first type parameter
                    generic.params.first().and_then(|param| {
                        if let GenericParam::Type(elem_ty) = param {
                            Some(elem_ty)
                        } else {
                            None
                        }
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Check if an expression is already a Vec.from() or similar shim constructor call
    fn is_vec_constructor(&self, expr: &Expr) -> bool {
        if let Expr::Call(call) = expr {
            if let Callee::Expr(callee_expr) = &call.callee {
                if let Expr::Member(member) = callee_expr.as_ref() {
                    if let Expr::Ident(ident) = member.obj.as_ref() {
                        // Check for Vec.from, Vec.new, VecDeque.from, etc.
                        let name = ident.sym.as_ref();
                        if matches!(name, "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap") {
                            if let MemberProp::Ident(prop) = &member.prop {
                                return matches!(prop.sym.as_ref(), "from" | "new");
                            }
                        }
                    }
                }
            }
        }
        false
    }

    /// Wrap an array expression with Vec.from<T>(arr)
    fn wrap_with_vec_from(&self, array_expr: Expr, element_type: &ResolvedType<'id>) -> Expr {
        // Don't double-wrap if already a Vec constructor
        if self.is_vec_constructor(&array_expr) {
            return array_expr;
        }

        self.shim_tracker().mark_used(ShimType::Vec);

        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let elem_ts_type = type_compiler.compile(element_type);

        // Generate: Vec.from<T>(array_expr)
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    "Vec".into(),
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

    pub(crate) fn compile_struct_literal(
        &self,
        struct_id: SymbolId,
        fields: &[(String, ResolvedExpression<'id>)],
        resolved_type: &ResolvedType<'id>,
    ) -> Expr {
        // Get field types from symbol table
        let field_types: HashMap<String, ResolvedType<'id>> = if let Some(SymbolInfo::Struct {
            fields: struct_fields,
            ..
        }) =
            self.module.symbol_table.get(struct_id)
        {
            struct_fields.iter().cloned().collect()
        } else {
            HashMap::new()
        };

        let props: Vec<PropOrSpread> = fields
            .iter()
            .map(|(name, value)| {
                let field_type = field_types.get(name);

                // Check if this field should be bigint but the value is a number literal
                let field_is_bigint = field_type
                    .is_some_and(|ty| matches!(ty, ResolvedType::Primitive(PrimitiveType::BigInt)));

                // Check if this field is Vec<T> - if so, compile with Vec context for proper nesting
                let is_vec_field = field_type.is_some_and(
                    |ty| matches!(ty, ResolvedType::Generic(g) if g.base.name == "Vec"),
                );

                let compiled_value = if is_vec_field {
                    // Compile array literal with Vec type context (handles nested Vec<Vec<T>>)
                    if let ResolvedExpressionKind::ArrayLiteral(elements) = &value.kind {
                        self.compile_array_literal(elements, field_type.unwrap())
                    } else {
                        self.compile_expr(value)
                    }
                } else {
                    self.compile_expr(value)
                };

                let final_value = if field_is_bigint && !self.is_bigint_expr(&compiled_value) {
                    // Wrap with BigInt()
                    Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                            "BigInt".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )))),
                        args: vec![ExprOrSpread {
                            spread: None,
                            expr: Box::new(compiled_value),
                        }],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
                    })
                } else {
                    compiled_value
                };

                PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                    swc_ecma_ast::KeyValueProp {
                        key: swc_ecma_ast::PropName::Ident(IdentName::new(
                            name.to_case(Case::Camel).into(),
                            DUMMY_SP,
                        )),
                        value: Box::new(final_value),
                    },
                )))
            })
            .collect();

        let obj_lit = Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props,
        });

        // Use type compiler to generate the full type with generics
        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let ts_type = type_compiler.compile(resolved_type);

        // Wrap with type assertion: { field: val } as StructName
        Expr::TsAs(swc_ecma_ast::TsAsExpr {
            span: DUMMY_SP,
            expr: Box::new(obj_lit),
            type_ann: Box::new(ts_type),
        })
    }

    pub(crate) fn compile_tuple_literal(&self, elements: &[ResolvedExpression<'id>]) -> Expr {
        let elems: Vec<Option<ExprOrSpread>> = elements
            .iter()
            .map(|e| {
                Some(ExprOrSpread {
                    spread: None,
                    expr: Box::new(self.compile_expr(e)),
                })
            })
            .collect();

        Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems,
        })
    }

    pub(crate) fn compile_array_literal(
        &self,
        elements: &[ResolvedExpression<'id>],
        array_type: &ResolvedType<'id>,
    ) -> Expr {
        // Get element type if this is a Vec (for nested Vec handling)
        let vec_elem_type = self.get_vec_element_type(array_type);

        let elems: Vec<Option<ExprOrSpread>> = elements
            .iter()
            .map(|e| {
                // If element type is also Vec and this element is an array literal, recurse
                let compiled = if let Some(elem_ty) = vec_elem_type {
                    if matches!(elem_ty, ResolvedType::Generic(g) if g.base.name == "Vec") {
                        if let ResolvedExpressionKind::ArrayLiteral(inner_elements) = &e.kind {
                            self.compile_array_literal(inner_elements, elem_ty)
                        } else {
                            self.compile_expr(e)
                        }
                    } else {
                        self.compile_expr(e)
                    }
                } else {
                    self.compile_expr(e)
                };
                Some(ExprOrSpread {
                    spread: None,
                    expr: Box::new(compiled),
                })
            })
            .collect();

        let array_expr = Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems,
        });

        // Check if the target type is Vec<T> - if so, wrap with Vec.from<T>()
        if let Some(elem_type) = vec_elem_type {
            return self.wrap_with_vec_from(array_expr, elem_type);
        }

        // If the element type is a tuple, wrap with explicit type assertion.
        // This prevents TypeScript from widening [string, bigint] to (string | bigint)[].
        let element_type = match array_type {
            ResolvedType::Array { element_type, .. } => Some(element_type.as_ref()),
            ResolvedType::Slice(element_type) => Some(element_type.as_ref()),
            _ => None,
        };

        if let Some(elem_ty) = element_type {
            if matches!(elem_ty, ResolvedType::Tuple(_)) {
                use crate::codegen::typescript::types::TypeCompiler;
                use swc_ecma_ast::{TsArrayType, TsAsExpr, TsType};

                let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
                let element_ts_type = type_compiler.compile(elem_ty);

                let array_ts_type = TsType::TsArrayType(TsArrayType {
                    span: DUMMY_SP,
                    elem_type: Box::new(element_ts_type),
                });

                return Expr::TsAs(TsAsExpr {
                    span: DUMMY_SP,
                    expr: Box::new(array_expr),
                    type_ann: Box::new(array_ts_type),
                });
            }
        }

        array_expr
    }
}
