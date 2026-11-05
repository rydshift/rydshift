//! A layout the code being generated knows, as the runtime's value and type of it.

use rydshift_ir::layout::TypeLayout;

use crate::runtime::Runtime;
use crate::swift::{Argument, Expression, Literal, Type};

/// The runtime's `SortLayout` of `layout`.
pub(super) fn known_layout(layout: &TypeLayout) -> Expression {
    let flag = |value: bool| Expression::Literal(Literal::Bool(value));
    Runtime::SortLayout.value().call_with(vec![
        Argument {
            label: Some("size".to_owned()),
            value: Expression::Typed {
                literal: Literal::Integer {
                    magnitude: u128::from(layout.memory.size),
                    negative: false,
                },
                ty: Type::named("Swift", &["Int"]),
            },
        },
        Argument {
            label: Some("copy".to_owned()),
            value: flag(layout.copy),
        },
        Argument {
            label: Some("freeze".to_owned()),
            value: flag(layout.freeze),
        },
    ])
}
