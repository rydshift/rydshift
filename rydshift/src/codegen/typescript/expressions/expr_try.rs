use super::TsCodegen;
use crate::codegen::Codegen;
use crate::registry::ResolvedType;
use crate::semantic::ResolvedExpression;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, BinExpr, BinaryOp, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr, Ident,
    IdentName, Lit, MemberExpr, MemberProp, ParenExpr, Pat, ReturnStmt, Stmt, UnaryExpr, UnaryOp,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_try_expr(&self, expr: &ResolvedExpression) -> Expr {
        let operand = self.compile_expr(expr);

        // We need to assign the operand to a temporary variable to avoid evaluating it multiple times
        // const __tryN = operand;
        let try_name = self.unique_try();
        let temp_var = Ident::new(try_name.into(), DUMMY_SP, SyntaxContext::empty());

        let var_decl = Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(
            swc_core::ecma::ast::VarDecl {
                span: DUMMY_SP,
                kind: swc_core::ecma::ast::VarDeclKind::Const,
                declare: false,
                decls: vec![swc_core::ecma::ast::VarDeclarator {
                    span: DUMMY_SP,
                    name: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                        id: temp_var.clone(),
                        type_ann: None,
                    }),
                    init: Some(Box::new(operand)),
                    definite: false,
                }],
                ctxt: SyntaxContext::empty(),
            },
        )));

        // Determine check logic based on type
        // For Result: if (!__try.ok) return __try; return __try.value;
        // For Option: if (__try === null || __try === undefined) return undefined; return __try;

        // Check if this is a Result type
        let is_result = match &expr.resolved_type {
            ResolvedType::Generic(generic) => generic.base.name == "Result",
            ResolvedType::Named(named) => named.name == "Result",
            // Default to Result handling for Unknown types (common with map_err, etc.)
            ResolvedType::Unknown => true,
            _ => false,
        };

        let (check_stmt, return_expr) = if is_result {
            // Result handling: throw on error so IIFE returns only the value type
            // The throw will propagate, matching Rust's early-return semantics
            (
                Stmt::If(swc_core::ecma::ast::IfStmt {
                    span: DUMMY_SP,
                    test: Box::new(Expr::Unary(UnaryExpr {
                        span: DUMMY_SP,
                        op: UnaryOp::Bang,
                        arg: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(temp_var.clone())),
                            prop: MemberProp::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                        })),
                    })),
                    cons: Box::new(Stmt::Throw(swc_core::ecma::ast::ThrowStmt {
                        span: DUMMY_SP,
                        arg: Box::new(Expr::Ident(temp_var.clone())),
                    })),
                    alt: None,
                }),
                Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(temp_var.clone())),
                    prop: MemberProp::Ident(IdentName::new("value".into(), DUMMY_SP)),
                }),
            )
        } else {
            // Option handling (default)
            (
                Stmt::If(swc_core::ecma::ast::IfStmt {
                    span: DUMMY_SP,
                    test: Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::EqEqEq,
                        left: Box::new(Expr::Ident(temp_var.clone())),
                        right: Box::new(Expr::Lit(Lit::Null(swc_core::ecma::ast::Null {
                            span: DUMMY_SP,
                        }))),
                    })), // Check for null (Option::None)
                    cons: Box::new(Stmt::Return(ReturnStmt {
                        span: DUMMY_SP,
                        arg: Some(Box::new(Expr::Ident(Ident::new(
                            "undefined".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )))), // Return undefined for TS compatibility
                    })),
                    alt: None,
                }),
                Expr::Ident(temp_var.clone()),
            )
        };

        // Wrap in IIFE: (() => { const __try = expr; check; return value; })()
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![
                            var_decl,
                            check_stmt,
                            Stmt::Return(ReturnStmt {
                                span: DUMMY_SP,
                                arg: Some(Box::new(return_expr)),
                            }),
                        ],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }
}
