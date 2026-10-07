//! Printing a generated swc module to source text.

use swc_core::common::comments::Comments;
use swc_core::common::sync::Lrc;
use swc_core::common::{DUMMY_SP, SourceMap};
use swc_core::ecma::ast::{ArrowExpr, BlockStmtOrExpr, Callee, Expr, Module, ParenExpr};
use swc_core::ecma::codegen::{Config, Emitter, text_writer::JsWriter};
use swc_core::ecma::transforms::base::fixer::fixer;
use swc_core::ecma::visit::{VisitMut, VisitMutWith};

/// Print a generated module. swc's fixer inserts the parentheses precedence requires,
/// then arrow bodies it misses are wrapped. The fixer strips parentheses it considers
/// redundant, so that wrapping has to run after it.
pub fn emit_module(mut module: Module, comments: Option<&dyn Comments>) -> Result<String, String> {
    module.visit_mut_with(&mut fixer(comments));
    module.visit_mut_with(&mut ParenthesizeObjectArrowBodies);
    let cm: Lrc<SourceMap> = Default::default();
    let mut buf = vec![];
    Emitter {
        cfg: Config::default(),
        cm: cm.clone(),
        comments,
        wr: JsWriter::new(cm, "\n", &mut buf, None),
    }
    .emit_module(&module)
    .map_err(|error| error.to_string())?;
    String::from_utf8(buf).map_err(|error| error.to_string())
}

/// Wraps an expression-bodied arrow whose body would begin with `{`, which JavaScript
/// parses as a block. swc's fixer handles a bare object literal but not one under a
/// TypeScript assertion such as `{ ... } as const`.
struct ParenthesizeObjectArrowBodies;

impl VisitMut for ParenthesizeObjectArrowBodies {
    fn visit_mut_arrow_expr(&mut self, arrow: &mut ArrowExpr) {
        arrow.visit_mut_children_with(self);
        if let BlockStmtOrExpr::Expr(body) = &mut *arrow.body
            && starts_with_object_literal(body)
        {
            let inner = std::mem::take(&mut **body);
            **body = Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(inner),
            });
        }
    }
}

/// Whether the printed form of `expr` begins with an object literal's `{`.
fn starts_with_object_literal(expr: &Expr) -> bool {
    match expr {
        Expr::Object(_) => true,
        Expr::TsConstAssertion(assertion) => starts_with_object_literal(&assertion.expr),
        Expr::TsAs(assertion) => starts_with_object_literal(&assertion.expr),
        Expr::TsSatisfies(assertion) => starts_with_object_literal(&assertion.expr),
        Expr::TsNonNull(assertion) => starts_with_object_literal(&assertion.expr),
        Expr::Member(member) => starts_with_object_literal(&member.obj),
        Expr::Call(call) => match &call.callee {
            Callee::Expr(callee) => starts_with_object_literal(callee),
            Callee::Super(_) | Callee::Import(_) => false,
        },
        Expr::Bin(binary) => starts_with_object_literal(&binary.left),
        Expr::Cond(conditional) => starts_with_object_literal(&conditional.test),
        Expr::Seq(sequence) => sequence
            .exprs
            .first()
            .is_some_and(|first| starts_with_object_literal(first)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use swc_core::common::SyntaxContext;
    use swc_core::ecma::ast::{
        BinExpr, BinaryOp, ExprStmt, Ident, ModuleItem, ObjectLit, Stmt, TsConstAssertion,
    };

    fn module_of(expr: Expr) -> Module {
        Module {
            span: DUMMY_SP,
            body: vec![ModuleItem::Stmt(Stmt::Expr(ExprStmt {
                span: DUMMY_SP,
                expr: Box::new(expr),
            }))],
            shebang: None,
        }
    }

    fn ident(name: &str) -> Box<Expr> {
        Box::new(Expr::Ident(Ident::new(
            name.into(),
            DUMMY_SP,
            SyntaxContext::empty(),
        )))
    }

    #[test]
    fn test_object_under_const_assertion_is_parenthesized() {
        let body = Expr::TsConstAssertion(TsConstAssertion {
            span: DUMMY_SP,
            expr: Box::new(Expr::Object(ObjectLit::default())),
        });
        let arrow = Expr::Arrow(ArrowExpr {
            body: Box::new(BlockStmtOrExpr::Expr(Box::new(body))),
            ..Default::default()
        });
        let code = emit_module(module_of(arrow), None).expect("module emits");
        assert!(code.contains("({} as const)"), "{code}");
    }

    #[test]
    fn test_right_operand_of_equal_precedence_keeps_parentheses() {
        let inner = BinExpr {
            span: DUMMY_SP,
            op: BinaryOp::Sub,
            left: ident("b"),
            right: ident("c"),
        };
        let outer = Expr::Bin(BinExpr {
            span: DUMMY_SP,
            op: BinaryOp::Sub,
            left: ident("a"),
            right: Box::new(Expr::Bin(inner)),
        });
        let code = emit_module(module_of(outer), None).expect("module emits");
        assert!(code.contains("a - (b - c)"), "{code}");
    }
}
