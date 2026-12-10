//! Properties of generated JavaScript expressions.

use oxc_ast::ast::{
    ArrayExpressionElement, AssignmentTarget, BinaryOperator, Expression as JsExpression,
    LogicalOperator, ObjectPropertyKind, Statement, UnaryOperator,
};
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::LogicalOp;
use rydshift_ir::types::Type;

use super::super::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn logical(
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
        JsExpression::ArrowFunctionExpression(_) | JsExpression::FunctionExpression(_) => true,
        JsExpression::StaticMemberExpression(member) => is_total(&member.object),
        JsExpression::ParenthesizedExpression(inner) => is_total(&inner.expression),
        JsExpression::TSAsExpression(inner) => is_total(&inner.expression),
        JsExpression::TSSatisfiesExpression(inner) => is_total(&inner.expression),
        JsExpression::TSNonNullExpression(inner) => is_total(&inner.expression),
        JsExpression::UnaryExpression(unary) => {
            matches!(
                unary.operator,
                UnaryOperator::LogicalNot
                    | UnaryOperator::BitwiseNot
                    | UnaryOperator::UnaryPlus
                    | UnaryOperator::UnaryNegation
                    | UnaryOperator::Void
                    | UnaryOperator::Typeof
            ) && is_total(&unary.argument)
        }
        JsExpression::BinaryExpression(binary) => {
            matches!(
                binary.operator,
                BinaryOperator::StrictEquality
                    | BinaryOperator::StrictInequality
                    | BinaryOperator::LessThan
                    | BinaryOperator::LessEqualThan
                    | BinaryOperator::GreaterThan
                    | BinaryOperator::GreaterEqualThan
                    | BinaryOperator::BitwiseAnd
                    | BinaryOperator::BitwiseOR
                    | BinaryOperator::BitwiseXOR
                    | BinaryOperator::ShiftLeft
                    | BinaryOperator::ShiftRight
                    | BinaryOperator::ShiftRightZeroFill
                    | BinaryOperator::Addition
                    | BinaryOperator::Subtraction
                    | BinaryOperator::Multiplication
            ) && is_total(&binary.left)
                && is_total(&binary.right)
        }
        JsExpression::LogicalExpression(logical) => {
            is_total(&logical.left) && is_total(&logical.right)
        }
        JsExpression::ConditionalExpression(conditional) => {
            is_total(&conditional.test)
                && is_total(&conditional.consequent)
                && is_total(&conditional.alternate)
        }
        JsExpression::ArrayExpression(array) => {
            array.elements.iter().all(|element| match element {
                ArrayExpressionElement::SpreadElement(_) | ArrayExpressionElement::Elision(_) => {
                    false
                }
                other => other.as_expression().is_some_and(is_total),
            })
        }
        JsExpression::ObjectExpression(object) => {
            object.properties.iter().all(|property| match property {
                ObjectPropertyKind::ObjectProperty(prop) => !prop.computed && is_total(&prop.value),
                ObjectPropertyKind::SpreadProperty(_) => false,
            })
        }
        other => is_inert(other),
    }
}

/// Whether running a statement always completes, in the sense of `is_total`.
pub(crate) fn is_total_statement(statement: &Statement<'_>) -> bool {
    match statement {
        Statement::EmptyStatement(_) => true,
        Statement::BlockStatement(block) => block.body.iter().all(is_total_statement),
        Statement::VariableDeclaration(declaration) => declaration
            .declarations
            .iter()
            .all(|declarator| declarator.init.as_ref().is_none_or(is_total)),
        Statement::ExpressionStatement(statement) => match &statement.expression {
            JsExpression::AssignmentExpression(assignment) => {
                let target_ok = match &assignment.left {
                    AssignmentTarget::AssignmentTargetIdentifier(_) => true,
                    AssignmentTarget::StaticMemberExpression(member) => is_total(&member.object),
                    _ => false,
                };
                target_ok && is_total(&assignment.right)
            }
            other => is_total(other),
        },
        Statement::IfStatement(if_stmt) => {
            is_total(&if_stmt.test)
                && is_total_statement(&if_stmt.consequent)
                && if_stmt.alternate.as_ref().is_none_or(is_total_statement)
        }
        _ => false,
    }
}
