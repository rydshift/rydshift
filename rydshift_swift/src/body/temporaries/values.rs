//! Swift forms used by holders of temporaries and operands.

use crate::swift::{Expression, Type};

/// Swift's optional of `ty`.
pub(super) fn optional(ty: Type) -> Type {
    Type::Named {
        path: vec!["Swift".to_owned(), "Optional".to_owned()],
        arguments: vec![ty],
    }
}

/// `.some(made)`, preserving an optional value inside an outer optional holder.
pub(in crate::body) fn some(made: Expression) -> Expression {
    Expression::Implicit("some".to_owned()).call(vec![made])
}
