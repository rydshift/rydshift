//! `&&` and `||`: the right operand evaluated only where the left does not decide.

use super::super::Lowering;
use super::{infix, prefix};
use crate::swift::throws::expression_throws;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::LogicalOp;

impl<'ir> Lowering<'ir, '_> {
    /// `&&` and `||`, which evaluate their right operand only when the left does not decide.
    pub(crate) fn logical(
        &mut self,
        op: LogicalOp,
        lhs: &'ir Expression,
        rhs: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let left = self.value(lhs, out)?;
        let mut needed = Vec::new();
        let right = self.value(rhs, &mut needed);
        let operator = match op {
            LogicalOp::And => "&&",
            LogicalOp::Or => "||",
        };
        // Swift's `&&` and `||` take what may throw untyped, which a function that throws a
        // `Panic` cannot: a right operand that may throw is evaluated as a statement.
        let throws = right.as_ref().is_some_and(expression_throws);
        if needed.is_empty() && !throws {
            return Some(infix(operator, left, right?));
        }
        // The right operand's statements run only when the left does not decide.
        // A right operand that diverges writes nothing.
        let name = self.fresh("decided");
        let ty = Some(SwiftType::named("Swift", &["Bool"]));
        out.push(match &right {
            Some(_) => Statement::Var {
                name: name.clone(),
                ty,
                value: Some(left),
            },
            None => Statement::Let {
                name: name.clone(),
                ty,
                value: Some(left),
            },
        });
        let undecided = match op {
            LogicalOp::And => SwiftExpression::name(&name),
            LogicalOp::Or => prefix("!", SwiftExpression::name(&name)),
        };
        if let Some(right) = right {
            needed.push(Statement::Assign {
                target: SwiftExpression::name(&name),
                value: right,
            });
        }
        out.push(Statement::If {
            condition: undecided,
            then: needed,
            otherwise: None,
        });
        Some(SwiftExpression::Name(name))
    }
}
