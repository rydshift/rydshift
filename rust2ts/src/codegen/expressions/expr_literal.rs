use crate::semantic::{PrimitiveType, ResolvedExpression, ResolvedLiteral, ResolvedType, SymbolId};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{ArrayLit, CallExpr, Callee, Expr, ExprOrSpread, Ident, IdentName, Lit, Number, ObjectLit, PropOrSpread, Str};
use super::Codegen;
use convert_case::{Case, Casing};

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
        _struct_id: SymbolId,
        fields: &[(String, ResolvedExpression<'id>)],
    ) -> Expr {
        let props: Vec<PropOrSpread> = fields
            .iter()
            .map(|(name, value)| {
                PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                    swc_ecma_ast::KeyValueProp {
                        key: swc_ecma_ast::PropName::Ident(IdentName::new(
                            name.to_case(Case::Camel).into(),
                            DUMMY_SP,
                        )),
                        value: Box::new(self.compile_expr(value)),
                    },
                )))
            })
            .collect();

        Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props,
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

    pub(crate) fn compile_array_literal(&self, elements: &[ResolvedExpression<'id>]) -> Expr {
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
}
