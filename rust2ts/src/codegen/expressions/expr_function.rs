use crate::semantic::{ResolvedExpression, SymbolInfo};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{CallExpr, Callee, Expr, ExprOrSpread, Ident, IdentName, MemberExpr, MemberProp};
use super::Codegen;
use convert_case::{Case, Casing};

impl<'a, 'id> Codegen<'a, 'id> {
    pub(crate) fn compile_function_call(
        &self,
        function_id: crate::semantic::SymbolId,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        let (func_name, owner_type) = if let Some(info) = self.module.symbol_table.get(function_id) {
            match info {
                SymbolInfo::Function {
                    name, owner_type, ..
                } => {
                    let escaped_name = self.escape_reserved_word(name);
                    (escaped_name, owner_type.clone())
                }
                _ => ("unknownFunction".to_string(), None),
            }
        } else {
            ("unknownFunction".to_string(), None)
        };

        // If the function belongs to a type (impl method), generate Namespace.method()
        let callee = if let Some(type_name) = owner_type {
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

        let compiled_args: Vec<ExprOrSpread> = args
            .iter()
            .map(|arg| ExprOrSpread {
                spread: None,
                expr: Box::new(self.compile_expr(arg)),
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
}