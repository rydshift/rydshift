//! A call handed a crossing closure, tried where that closure throws.

use crate::swift::Expression as SwiftExpression;

/// `call`, a call handed `crossing`, a crossing closure, tried where that closure can throw.
pub(super) fn tried_where(crossing: &SwiftExpression, call: SwiftExpression) -> SwiftExpression {
    if throws(crossing) { call.tried() } else { call }
}

/// `call`, tried where either of the two crossings it is handed throws.
pub(super) fn tried_where_either(
    first: &SwiftExpression,
    second: &SwiftExpression,
    call: SwiftExpression,
) -> SwiftExpression {
    if throws(first) || throws(second) {
        call.tried()
    } else {
        call
    }
}

/// Whether `crossing` is a closure that throws.
fn throws(crossing: &SwiftExpression) -> bool {
    matches!(
        crossing,
        SwiftExpression::Closure {
            throws: Some(_),
            ..
        }
    )
}
