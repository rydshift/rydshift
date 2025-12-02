use super::Codegen;
use crate::semantic::ResolvedExpression;
use swc_common::DUMMY_SP;
use swc_ecma_ast::{Expr, IdentName, Lit, ObjectLit, ParenExpr, PropOrSpread};

impl<'a, 'id> Codegen<'a, 'id> {
    /// Compile prelude enum variants (Some, None, Ok, Err)
    pub(crate) fn compile_prelude_enum_variant(
        &self,
        enum_name: &str,
        variant_name: &str,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        match (enum_name, variant_name) {
            // Some(value) -> value (in TS, we use T | null for Option<T>)
            ("Option", "Some") => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                }
            }
            // None -> null
            ("Option", "None") => Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP })),
            // Ok(value) -> ({ ok: true, value: value })
            // Wrapped in parens to prevent misinterpretation as a block in arrow functions
            ("Result", "Ok") => {
                let value_expr = if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                };
                let props = vec![
                    PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                "ok".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                span: DUMMY_SP,
                                value: true,
                            }))),
                        },
                    ))),
                    PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                "value".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(value_expr),
                        },
                    ))),
                ];
                // Wrap in parentheses to ensure it's parsed as an object literal, not a block
                Expr::Paren(ParenExpr {
                    span: DUMMY_SP,
                    expr: Box::new(Expr::Object(ObjectLit {
                        span: DUMMY_SP,
                        props,
                    })),
                })
            }
            // Err(error) -> ({ ok: false, error: error })
            // Wrapped in parens to prevent misinterpretation as a block in arrow functions
            ("Result", "Err") => {
                let error_expr = if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                };
                let props = vec![
                    PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                "ok".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                span: DUMMY_SP,
                                value: false,
                            }))),
                        },
                    ))),
                    PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                "error".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(error_expr),
                        },
                    ))),
                ];
                // Wrap in parentheses to ensure it's parsed as an object literal, not a block
                Expr::Paren(ParenExpr {
                    span: DUMMY_SP,
                    expr: Box::new(Expr::Object(ObjectLit {
                        span: DUMMY_SP,
                        props,
                    })),
                })
            }
            // Default fallback
            _ => self.undefined_expr(),
        }
    }
}
