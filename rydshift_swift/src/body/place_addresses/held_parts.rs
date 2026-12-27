//! The parts of a variable that hold a box or a reference, read as Swift holds them, which say where
//! what they refer to lies.

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::expressions::tuple_field;
use super::super::references::without_copy;
use crate::swift::Expression as SwiftExpression;

/// The local that `reference`, read through references alone, is read out of.
pub(super) fn behind(reference: &Expression) -> Option<LocalId> {
    match &without_copy(reference).kind {
        ExpressionKind::Local(local) => Some(*local),
        ExpressionKind::Deref(inner) => behind(inner),
        _ => None,
    }
}

impl Lowering<'_, '_> {
    /// `place`, a variable or a field of one, read as Swift holds it: none for any other place.
    pub(super) fn held_part_of(
        &self,
        place: &Expression,
        held: &dyn Fn(LocalId) -> Option<SwiftExpression>,
    ) -> Option<SwiftExpression> {
        let place = without_copy(place);
        match &place.kind {
            // What a borrow of a place refers to is that place.
            ExpressionKind::Deref(reference)
                if let ExpressionKind::Borrow { place, .. } = &without_copy(reference).kind =>
            {
                self.held_part_of(place, held)
            }
            // One held as the value its reference refers to keeps no place.
            ExpressionKind::Local(local)
                if self.module.held_reference(&place.ty) && !self.holds_addressed_local(*local) =>
            {
                None
            }
            ExpressionKind::Local(local) => held(*local),
            ExpressionKind::Field {
                base,
                symbol,
                variant,
                field,
                ..
            } => {
                let base = self.held_part_of(base, held)?;
                Some(base.member(&self.field_member(*symbol, *variant, *field, place.span)?))
            }
            ExpressionKind::TupleField { base, index } => {
                let single = matches!(&base.ty, Type::Tuple(parts) if parts.len() == 1);
                Some(tuple_field(self.held_part_of(base, held)?, *index, single))
            }
            ExpressionKind::Deref(reference)
                if matches!(reference.ty, Type::Reference { mutable: false, .. }) =>
            {
                let read = self.held_part_of(reference, held)?;
                Some(if self.module.addressed_reference(&reference.ty) {
                    read.member("value")
                } else {
                    read
                })
            }
            _ => None,
        }
    }
}
