//! Whether a constant reads a const parameter: a structural one, a literal or a product of them,
//! reads none, and one computed of the parameters in scope does.

use super::{Expression, ExpressionKind, Literal};
use crate::call::ConstArgument;

impl Expression {
    /// Whether it is a literal or a product of them, which reads no const parameter.
    pub fn is_structural(&self) -> bool {
        if let ExpressionKind::Literal(literal) = &self.kind {
            return !matches!(literal, Literal::ConstParameter(_));
        }
        if let ExpressionKind::Tuple(parts) | ExpressionKind::Array(parts) = &self.kind {
            return parts.iter().all(Expression::is_structural);
        }
        if let ExpressionKind::Borrow { place, .. }
        | ExpressionKind::Coerce { operand: place, .. } = &self.kind
        {
            return place.is_structural();
        }
        if let ExpressionKind::Adt { fields, .. } = &self.kind {
            return fields.iter().all(|(_, field)| field.is_structural());
        }
        false
    }
}

impl ConstArgument {
    /// Whether it reads a const parameter of the code that names it, which only that code's
    /// callers choose.
    pub fn mentions_parameters(&self) -> bool {
        match self {
            Self::Parameter(_) => true,
            Self::Value { .. } => false,
            Self::Built { expression, .. } => !expression.is_structural(),
        }
    }
}
