use crate::codegen::types::TypeCompiler;
use crate::semantic::{PrimitiveType, ResolvedExpression, ResolvedLiteral, ResolvedType, SymbolId, SymbolInfo};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{ArrayLit, CallExpr, Callee, Expr, ExprOrSpread, Ident, IdentName, Lit, Number, ObjectLit, PropOrSpread, Str};
use super::Codegen;
use convert_case::{Case, Casing};
use std::collections::HashMap;

impl<'a, 'id> Codegen<'a, 'id> {
    pub(crate) fn compile_literal(&self, lit: &ResolvedLiteral, ty: Option<&ResolvedType<'id>>) -> Expr {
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

    pub(crate) fn compile_struct_literal(
        &self,
        struct_id: SymbolId,
        fields: &[(String, ResolvedExpression<'id>)],
        resolved_type: &ResolvedType<'id>,
    ) -> Expr {
        // Get field types from symbol table
        let field_types: HashMap<String, ResolvedType<'id>> =
            if let Some(SymbolInfo::Struct { fields: struct_fields, .. }) =
                self.module.symbol_table.get(struct_id)
            {
                struct_fields.iter().cloned().collect()
            } else {
                HashMap::new()
            };

        let props: Vec<PropOrSpread> = fields
            .iter()
            .map(|(name, value)| {
                let compiled_value = self.compile_expr(value);

                // Check if this field should be bigint but the value is a number literal
                let field_is_bigint = field_types
                    .get(name)
                    .is_some_and(|ty| matches!(ty, ResolvedType::Primitive(PrimitiveType::BigInt)));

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
        let type_compiler = TypeCompiler::new();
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

        // If the element type is a tuple, wrap with explicit type assertion.
        // This prevents TypeScript from widening [string, bigint] to (string | bigint)[].
        let element_type = match array_type {
            ResolvedType::Array { element_type, .. } => Some(element_type.as_ref()),
            ResolvedType::Slice(element_type) => Some(element_type.as_ref()),
            _ => None,
        };

        if let Some(elem_ty) = element_type {
            if matches!(elem_ty, ResolvedType::Tuple(_)) {
                use crate::codegen::types::TypeCompiler;
                use swc_ecma_ast::{TsArrayType, TsAsExpr, TsType};

                let type_compiler = TypeCompiler::new();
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
