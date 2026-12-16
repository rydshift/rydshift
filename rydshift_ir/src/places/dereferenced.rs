//! The calls whose reference is only read or written through where it is given: the place of an
//! assignment, or a value copied out. Nothing can read the address of such a reference, so a back
//! end that cannot name where it points need not refuse it.

use std::collections::HashSet;

use crate::body::Body;
use crate::expression::ExpressionKind;
use crate::symbol::SpanId;
use crate::types::Type;
use crate::walk_ref::visit_expression;

use super::roots::uncopied;

/// The span of each call of `body` whose reference is read or written through, and nothing else,
/// where it is given.
pub fn dereferenced_calls(body: &Body) -> HashSet<SpanId> {
    let mut found = HashSet::new();
    visit_expression(&body.value, &mut |expression| {
        let mut place = match &expression.kind {
            ExpressionKind::Assign { target, .. } | ExpressionKind::AssignOp { target, .. } => {
                target.as_ref()
            }
            ExpressionKind::Copy { operand, .. } => operand.as_ref(),
            _ => return,
        };
        // A field or an array's element of the place is read or written through the same one.
        while let ExpressionKind::Field { base, .. }
        | ExpressionKind::TupleField { base, .. }
        | ExpressionKind::Index { base, .. } = &place.kind
            && matches!(base.ty, Type::Adt(..) | Type::Tuple(_) | Type::Array { .. })
        {
            place = base.as_ref();
        }
        if let ExpressionKind::Deref(reference) = &place.kind
            && let ExpressionKind::Call { .. } = &uncopied(reference).kind
        {
            found.insert(uncopied(reference).span);
        }
    });
    found
}
