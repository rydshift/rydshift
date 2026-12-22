//! Where an expression is a place: the step it takes to reach it, and the local it is a part of.

use super::{Expression, ExpressionKind, PlaceStep};
use crate::body::PartStep;
use crate::std_item::StdType;
use crate::symbol::LocalId;
use crate::types::Type;

impl Expression {
    /// The place this expression names, one step at a time; `None` for a value.
    pub fn place_step(&self) -> Option<PlaceStep<'_>> {
        match &self.kind {
            ExpressionKind::Local(local) => Some(PlaceStep::Local(*local)),
            ExpressionKind::TupleField { base, .. } | ExpressionKind::Field { base, .. } => {
                Some(PlaceStep::Field(base))
            }
            ExpressionKind::StdField { base, .. } => Some(PlaceStep::StdField(base)),
            ExpressionKind::Index { base, index, .. } => Some(PlaceStep::Index { base, index }),
            ExpressionKind::Deref(inner) => Some(PlaceStep::Deref(inner)),
            ExpressionKind::Copy { operand, .. } => Some(PlaceStep::Copy(operand)),
            ExpressionKind::Literal(_)
            | ExpressionKind::Item(_)
            | ExpressionKind::Static(_)
            | ExpressionKind::StaticMut(_)
            | ExpressionKind::Function(_)
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Constant { .. }
            | ExpressionKind::TraitFunction { .. }
            | ExpressionKind::Unary { .. }
            | ExpressionKind::Cast(_)
            | ExpressionKind::Coerce { .. }
            | ExpressionKind::Binary { .. }
            | ExpressionKind::Logical { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::Call { .. }
            | ExpressionKind::CallValue { .. }
            | ExpressionKind::Closure { .. }
            | ExpressionKind::Yield(_)
            | ExpressionKind::Scope { .. }
            | ExpressionKind::Computed { .. }
            | ExpressionKind::Temporary { .. }
            | ExpressionKind::Try { .. }
            | ExpressionKind::If { .. }
            | ExpressionKind::Match { .. }
            | ExpressionKind::For { .. }
            | ExpressionKind::Loop { .. }
            | ExpressionKind::Labelled { .. }
            | ExpressionKind::Break { .. }
            | ExpressionKind::Continue { .. }
            | ExpressionKind::Block(_)
            | ExpressionKind::Assign { .. }
            | ExpressionKind::AssignOp { .. }
            | ExpressionKind::Return(_)
            | ExpressionKind::Borrow { .. }
            | ExpressionKind::Tuple(_)
            | ExpressionKind::Array(_)
            | ExpressionKind::Repeat { .. }
            | ExpressionKind::Adt { .. }
            | ExpressionKind::StdAdt { .. }
            | ExpressionKind::Range { .. }
            | ExpressionKind::FormatArguments { .. }
            | ExpressionKind::IntegerCrossing { .. } => None,
        }
    }
}

impl Expression {
    /// This expression under the scopes around it.
    pub fn unscoped(&self) -> &Self {
        if let ExpressionKind::Scope { value, .. } = &self.kind {
            value.unscoped()
        } else {
            self
        }
    }

    /// The local this place is a part of, and the fields that lead from the local to it. A
    /// box is the value it holds, so what it holds is reached with no step. None when the
    /// place is reached through anything else: a dereference of a reference, an index.
    pub fn part_of_local(&self) -> Option<(LocalId, Vec<PartStep>)> {
        if let ExpressionKind::Local(local) | ExpressionKind::Temporary { local, .. } = &self.kind {
            return Some((*local, Vec::new()));
        }
        if let ExpressionKind::Deref(boxed) = &self.kind
            && matches!(boxed.ty, Type::Std(StdType::Box, _))
        {
            return boxed.part_of_local();
        }
        let (base, step) = if let ExpressionKind::TupleField { base, index } = &self.kind {
            (
                base,
                PartStep::Field {
                    variant: 0,
                    field: *index,
                },
            )
        } else if let ExpressionKind::Field {
            base,
            variant,
            field,
            ..
        } = &self.kind
        {
            (
                base,
                PartStep::Field {
                    variant: *variant,
                    field: *field,
                },
            )
        } else if let ExpressionKind::StdField { base, field } = &self.kind {
            (base, PartStep::StdField(*field))
        } else {
            return None;
        };
        let (local, mut path) = base.part_of_local()?;
        path.push(step);
        Some((local, path))
    }
}
