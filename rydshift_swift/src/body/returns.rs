//! A `return`, which drops what every scope of the function owns once its value is computed.

use rydshift_ir::types::Type;

use super::Lowering;
use super::owned::Depth;
use crate::swift::{Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// `return value`, after what the function's scopes own is dropped: the value is computed
    /// first, as Rust computes it before it drops anything.
    pub(super) fn returning(
        &mut self,
        value: Option<(SwiftExpression, &Type)>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let exits = self.exits(Depth::FUNCTION)?;
        if exits.is_empty() {
            out.push(Statement::Return(value.map(|(value, _)| value)));
            return Some(());
        }
        let value = match value {
            Some((value, ty)) => {
                let ty = self.module.swift_type(ty, None)?;
                let result = self.fresh("result");
                out.push(Statement::Let {
                    name: result.clone(),
                    ty: Some(ty),
                    value: Some(value),
                });
                Some(SwiftExpression::Name(result))
            }
            None => None,
        };
        out.extend(exits);
        out.push(Statement::Return(value));
        Some(())
    }

    /// `return value`, of a value that reads nothing a scope owns, after what the function's
    /// scopes own is dropped.
    pub(super) fn returning_settled(
        &mut self,
        value: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let exits = self.exits(Depth::FUNCTION)?;
        out.extend(exits);
        out.push(Statement::Return(Some(value)));
        Some(())
    }
}
