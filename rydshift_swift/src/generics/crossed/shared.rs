//! A pointer, cell or lock whose value the callee holds otherwise than the caller. It crosses as
//! a view of the original that shares its counts, borrows or lock: an `Rc` or a `Weak` holds a
//! copy of the value, which only its one pointer could change, and a cell or a lock reads and
//! writes the original's value through a conversion each way.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::swift::throws::{expression_throws, may_throw};
use crate::swift::{Expression as SwiftExpression, Statement};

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
        Some(value.member("crossed").call(vec![each]).tried())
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
    /// calls as its value is read or written, and so cannot throw.
    fn placed_crossing(
        &mut self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (from, to) = self.sides(declared, instantiation, toward, span)?;
        let name = self.fresh("crossing");
        let mut body = Vec::new();
        let crossed = self.crossed(
            SwiftExpression::name(&name),
            declared,
            instantiation,
            toward,
            span,
            &mut body,
        )?;
        if may_throw(&body) || expression_throws(&crossed) {
            return self.module.unsupported(Some(span), CROSSING);
        }
        body.push(Statement::Return(Some(crossed)));
        Some(SwiftExpression::Closure {
            params: vec![(name, from)],
            throws: None,
            output: to,
            body,
        })
    }
}
