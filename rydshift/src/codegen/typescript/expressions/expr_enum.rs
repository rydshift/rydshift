use super::TsCodegen;
use crate::semantic::ResolvedExpression;
use swc_core::common::DUMMY_SP;
use swc_core::ecma::ast::{Expr, IdentName, Lit, ObjectLit, PropOrSpread, TsConstAssertion};

impl<'a, 'id> TsCodegen<'a, 'id> {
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
            ("Option", "None") => Expr::Lit(Lit::Null(swc_core::ecma::ast::Null { span: DUMMY_SP })),
            // Ok(value) -> ({ ok: true, value: value } as const)
            ("Result", "Ok") => {
                let value_expr = if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                };
                let props = vec![
                    PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                "ok".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                                span: DUMMY_SP,
                                value: true,
                            }))),
                        },
                    ))),
                    PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                "value".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(value_expr),
                        },
                    ))),
                ];
                // Use as const to preserve literal types for ok: true
                Expr::TsConstAssertion(TsConstAssertion {
                    span: DUMMY_SP,
                    expr: Box::new(Expr::Object(ObjectLit {
                        span: DUMMY_SP,
                        props,
                    })),
                })
            }
            // Err(error) -> ({ ok: false, error: error } as const)
            ("Result", "Err") => {
                let error_expr = if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                };
                let props = vec![
                    PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                "ok".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                                span: DUMMY_SP,
                                value: false,
                            }))),
                        },
                    ))),
                    PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                "error".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(error_expr),
                        },
                    ))),
                ];
                // Use as const to preserve literal types for ok: false
                Expr::TsConstAssertion(TsConstAssertion {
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
