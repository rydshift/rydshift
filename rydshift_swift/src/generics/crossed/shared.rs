//! A pointer, cell or lock whose value the callee holds otherwise than the caller. It crosses as
//! a view of the original that shares its counts, borrows or lock: an `Rc` or a `Weak` holds a
//! copy of the value, which only its one pointer could change, and a cell or a lock reads and
//! writes the original's value through a conversion each way.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::tried::tried_where;
use super::{Instantiation, Toward};
use crate::body::Lowering;
use crate::swift::Expression as SwiftExpression;

impl Lowering<'_, '_> {
    /// `value`, an `Rc` or a `Weak` of `element`, as the side `toward` holds it.
    pub(super) fn crossed_counted(
        &mut self,
        value: SwiftExpression,
        element: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let each = self.crossing(element, instantiation, toward, span)?;
        Some(tried_where(
            &each,
            value.member("crossed").call(vec![each.clone()]),
        ))
    }

    /// `value`, a cell or a lock of `element`, as the side `toward` holds it: a view of it that
    /// reads its value toward that side and writes back toward the other.
    pub(super) fn crossed_placed(
        &mut self,
        value: SwiftExpression,
        element: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let reading = self.placed_crossing(element, instantiation, toward, span)?;
        let writing = self.placed_crossing(element, instantiation, toward.back(), span)?;
        Some(value.member("crossed").call(vec![reading, writing]))
    }

    /// The closure that makes a value of `declared` the side `toward` holds, which a cell's view
    /// calls as its value is read or written. A crossing makes what it hands of the value without
    /// calling it, so it cannot throw.
    pub(super) fn placed_crossing(
        &mut self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let crossing = self.crossing(declared, instantiation, toward, span)?;
        if matches!(
            crossing,
            SwiftExpression::Closure {
                throws: Some(_),
                ..
            }
        ) {
            self.module.error(
                span,
                "rydshift: a crossing of a value a cell's view reads that calls what it crosses",
            );
            return None;
        }
        Some(crossing)
    }
}
