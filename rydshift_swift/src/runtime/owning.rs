//! A function as the runtime's `Owning` of it.

use super::Runtime;
use crate::swift::{Argument, Expression, Literal};

/// `function`, which owns nothing, as the runtime's `Owning` of a `dyn Fn…`, with nothing to drop.
pub(crate) fn owning_of(function: Expression) -> Expression {
    Runtime::Owning.value().call_with(vec![
        Argument {
            label: None,
            value: function,
        },
        Argument {
            label: Some("drop".to_owned()),
            value: Expression::Literal(Literal::Nil),
        },
    ])
}
