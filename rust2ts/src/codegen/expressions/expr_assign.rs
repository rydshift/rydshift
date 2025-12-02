use super::Codegen;
use crate::semantic::{ResolvedAssignOp, ResolvedExpression};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{AssignExpr, AssignOp, Expr, Ident};

impl<'a, 'id> Codegen<'a, 'id> {
    pub(crate) fn compile_assign(
        &self,
        target: &ResolvedExpression<'id>,
        op: &ResolvedAssignOp,
        value: &ResolvedExpression<'id>,
    ) -> Expr {
        let target_expr = self.compile_expr(target);
        let value_expr = self.compile_expr(value);

        // Map ResolvedAssignOp to SWC AssignOp
        let assign_op = match op {
            ResolvedAssignOp::Assign => AssignOp::Assign,
            ResolvedAssignOp::AddAssign => AssignOp::AddAssign,
            ResolvedAssignOp::SubAssign => AssignOp::SubAssign,
            ResolvedAssignOp::MulAssign => AssignOp::MulAssign,
            ResolvedAssignOp::DivAssign => AssignOp::DivAssign,
            ResolvedAssignOp::RemAssign => AssignOp::ModAssign,
            ResolvedAssignOp::BitAndAssign => AssignOp::BitAndAssign,
            ResolvedAssignOp::BitOrAssign => AssignOp::BitOrAssign,
            ResolvedAssignOp::BitXorAssign => AssignOp::BitXorAssign,
            ResolvedAssignOp::ShlAssign => AssignOp::LShiftAssign,
            ResolvedAssignOp::ShrAssign => AssignOp::RShiftAssign,
        };

        // Convert target to AssignTarget
        let left = self.expr_to_assign_target(target_expr);

        Expr::Assign(AssignExpr {
            span: DUMMY_SP,
            op: assign_op,
            left,
            right: Box::new(value_expr),
        })
    }
    /// Convert an Expr to an AssignTarget for use in assignment expressions
    fn expr_to_assign_target(&self, expr: Expr) -> swc_ecma_ast::AssignTarget {
        match expr {
            Expr::Ident(ident) => swc_ecma_ast::AssignTarget::Simple(
                swc_ecma_ast::SimpleAssignTarget::Ident(swc_ecma_ast::BindingIdent {
                    id: ident,
                    type_ann: None,
                }),
            ),
            Expr::Member(member) => {
                swc_ecma_ast::AssignTarget::Simple(swc_ecma_ast::SimpleAssignTarget::Member(member))
            }
            _ => {
                // For other expressions, wrap in a simple ident as fallback
                swc_ecma_ast::AssignTarget::Simple(swc_ecma_ast::SimpleAssignTarget::Ident(
                    swc_ecma_ast::BindingIdent {
                        id: Ident::new("_".into(), DUMMY_SP, SyntaxContext::empty()),
                        type_ann: None,
                    },
                ))
            }
        }
    }
}
