//! Properties of generated JavaScript expressions.

use oxc_ast::ast::{
    AssignmentTarget, Expression as JsExpression, LogicalOperator, Statement, UnaryOperator,
};

use super::super::TsCodegen;
use crate::codegen::traits::Codegen;
use crate::ir::expression::Expression;
use crate::ir::operator::LogicalOp;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn logical(
        &self,
        op: LogicalOp,
        lhs: &Expression,
        rhs: &Expression,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let operator = match op {
            LogicalOp::And => LogicalOperator::And,
            LogicalOp::Or => LogicalOperator::Or,
        };
        let left = self.compile_expr(lhs);
        let mut right = None;
        let statements = self.collect(|| right = Some(self.compile_expr(rhs)));
        let Some(right) = right else {
            return self.rejected(
                rhs.span,
                "rydshift: logical expression without a right operand",
            );
        };
        if statements.is_empty() {
            return js.logical(left, operator, right);
        }
        let name = self.temp("b");
        self.push(js.let_decl(&name, Some(js.ty_boolean()), Some(left), false));
        let test = match op {
            LogicalOp::And => js.ident(&name),
            LogicalOp::Or => js.not(js.ident(&name)),
        };
        let mut body = Vec::new();
        for statement in statements {
            if is_uninitialized_declaration(&statement) {
                self.push(statement);
            } else {
                body.push(statement);
            }
        }
        // A right operand that diverges has no value to give, and leaves the branch itself.
        if !matches!(rhs.ty, Type::Never) {
            body.push(js.expr_stmt(js.assign(js.target_ident(&name), right)));
        }
        self.push(js.if_stmt(test, body, None));
        js.ident(&name)
    }
}

fn is_uninitialized_declaration(statement: &Statement<'_>) -> bool {
    let Statement::VariableDeclaration(declaration) = statement else {
        return false;
    };
    declaration
        .declarations
        .iter()
        .all(|declarator| declarator.init.is_none())
}

/// Whether an expression reads nothing that a later statement could change.
pub(crate) fn is_constant(expression: &JsExpression<'_>) -> bool {
    matches!(
        expression,
        JsExpression::NumericLiteral(_)
            | JsExpression::StringLiteral(_)
            | JsExpression::BooleanLiteral(_)
            | JsExpression::NullLiteral(_)
            | JsExpression::BigIntLiteral(_)
    )
}

/// Whether evaluating an expression can have no effect, so that discarding it emits nothing.
pub(crate) fn is_inert(expression: &JsExpression<'_>) -> bool {
    match expression {
        JsExpression::Identifier(_)
        | JsExpression::NumericLiteral(_)
        | JsExpression::StringLiteral(_)
        | JsExpression::BooleanLiteral(_)
        | JsExpression::NullLiteral(_)
        | JsExpression::BigIntLiteral(_) => true,
        // `void 0`, which is how `undefined` is written, and negated literals.
        JsExpression::UnaryExpression(unary) => {
            matches!(
                unary.operator,
                UnaryOperator::Void | UnaryOperator::UnaryNegation
            ) && is_inert(&unary.argument)
        }
        _ => false,
    }
}

/// Whether evaluating an expression always completes: it cannot panic, and it cannot leave the
/// function it is in.
pub(crate) fn is_total(expression: &JsExpression<'_>) -> bool {
    match expression {
        JsExpression::StaticMemberExpression(member) => is_total(&member.object),
        other => is_inert(other),
    }
}

/// Whether running a statement always completes, in the sense of `is_total`.
pub(crate) fn is_total_statement(statement: &Statement<'_>) -> bool {
    match statement {
        Statement::VariableDeclaration(declaration) => declaration
            .declarations
            .iter()
            .all(|declarator| declarator.init.as_ref().is_none_or(is_total)),
        Statement::ExpressionStatement(statement) => match &statement.expression {
            JsExpression::AssignmentExpression(assignment) => {
                matches!(
                    assignment.left,
                    AssignmentTarget::AssignmentTargetIdentifier(_)
                ) && is_total(&assignment.right)
            }
            _ => false,
        },
        _ => false,
    }
}
