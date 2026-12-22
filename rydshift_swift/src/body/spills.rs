//! Values bound to constants of their own, so what runs after them cannot change them.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// Declares `value` in a constant of its own, so what runs after it cannot change it.
    pub(crate) fn spill(
        &mut self,
        value: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> SwiftExpression {
        let name = self.fresh("value");
        self.held.insert(name.clone());
        out.push(Statement::Let {
            name: name.clone(),
            ty: None,
            value: Some(value),
        });
        SwiftExpression::Name(name)
    }

    /// `value`, of `ty`, bound to a fresh constant of that type, which Swift would otherwise
    /// warn of where it infers `()` or an optional of it.
    pub(crate) fn spill_typed(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let swift_type = self.ty(ty, span)?;
        let name = self.fresh("value");
        self.held.insert(name.clone());
        out.push(Statement::Let {
            name: name.clone(),
            ty: Some(swift_type),
            value: Some(value),
        });
        Some(SwiftExpression::Name(name))
    }

    /// Whether `value` can be evaluated later than written with the same result: nothing that
    /// runs between can change a literal or a constant the lowering bound.
    pub(crate) fn settled(&self, value: &SwiftExpression) -> bool {
        matches!(
            value,
            SwiftExpression::Literal(_)
                | SwiftExpression::Typed { .. }
                | SwiftExpression::Implicit(_)
        ) || matches!(value, SwiftExpression::Tuple(parts) if parts.is_empty())
            || matches!(value, SwiftExpression::Name(name) if self.held.contains(name))
    }
}
