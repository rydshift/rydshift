//! A `for` loop over a range of integers.

use super::super::{Dest, Lowering};
use super::Bounds;
use crate::runtime::Runtime;
use crate::swift::names::{Access, Locals, statement_names};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::Param;

impl<'ir> Lowering<'ir, '_> {
    /// `for item in start..end` / `start..=end`: Swift's native `Range` / `ClosedRange` loop,
    /// guarded so an empty range (`start >= end` or `start > end`) does not trap. Inside an async
    /// body, keeps a typed `Optional` cursor so suspension points can save its Swift type.
    pub(super) fn integer_loop(
        &mut self,
        label: String,
        item: &'ir Param,
        bounds: Bounds<'ir>,
        body: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let item_type = self.ty(&item.ty, item.span)?;
        let start = self.value(bounds.start, out)?;
        let start = if self.suspending {
            self.spill_typed(start, &item.ty, bounds.start.span, out)?
        } else {
            self.spill(start, out)
        };
        let end = self.value(bounds.end, out)?;
        let end = if self.suspending {
            self.spill_typed(end, &item.ty, bounds.end.span, out)?
        } else {
            self.spill(end, out)
        };
        if self.suspending {
            let next = self.fresh("next");
            let integers = |member: &str, arguments: Vec<SwiftExpression>| {
                SwiftExpression::TypeName(Runtime::Integer.ty(vec![item_type.clone()]))
                    .member(member)
                    .call(arguments)
            };
            out.push(Statement::Var {
                name: next.clone(),
                ty: Some(SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![item_type.clone()],
                }),
                value: Some(integers("rangeStart", vec![start, end.clone()])),
            });
            let (bound, mut statements) = self.param_binding(item)?;
            // The loop reads its item to step past it, which Swift cannot do of `_`.
            let name = if bound == "_" {
                self.fresh("item")
            } else {
                bound
            };
            statements.insert(
                0,
                Statement::Assign {
                    target: SwiftExpression::Name(next.clone()),
                    value: integers("rangeNext", vec![SwiftExpression::Name(name.clone()), end]),
                },
            );
            let _ = self.lower_into(body, &Dest::Discard, &mut statements);
            out.push(Statement::WhileLet {
                label: Some(label),
                name,
                ty: item_type,
                value: SwiftExpression::Name(next),
                body: statements,
            });
            return Some(());
        }
        let (bound, mut statements) = self.param_binding(item)?;
        let _ = self.lower_into(body, &Dest::Discard, &mut statements);
        let mut used = false;
        statement_names(&statements, Locals::Walked, &mut |found, access| {
            if access == Access::Read && found == bound {
                used = true;
            }
        });
        let name = if used { bound } else { "_".to_owned() };
        let (guard_op, range_op) = if bounds.inclusive {
            ("<=", "...")
        } else {
            ("<", "..<")
        };
        let condition = SwiftExpression::Binary {
            operator: guard_op,
            lhs: Box::new(start.clone()),
            rhs: Box::new(end.clone()),
        };
        let sequence = SwiftExpression::Binary {
            operator: range_op,
            lhs: Box::new(start),
            rhs: Box::new(end),
        };
        out.push(Statement::If {
            condition,
            then: vec![Statement::ForIn {
                label: Some(label),
                name,
                ty: item_type,
                sequence,
                body: statements,
            }],
            otherwise: None,
        });
        Some(())
    }
}
