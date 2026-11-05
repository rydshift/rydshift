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
                    magnitude: u128::from(layout.size),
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

/// The runtime's type of what Rust's sorts read of `layout`: its size, written bit by bit from
/// the highest, and whether it is `Copy` and `Freeze`.
pub(super) fn sort_layout_kind(layout: &TypeLayout) -> Type {
    let kind = |name: &str, arguments: Vec<Type>| {
        Runtime::SortLayout.ty(Vec::new()).member(name, arguments)
    };
    let flag = |set: bool| kind(if set { "Yes" } else { "No" }, Vec::new());
    let size = (0..u64::BITS)
        .rev()
        .filter_map(|shift| layout.size.checked_shr(shift))
        .skip_while(|rest| *rest == 0)
        .fold(kind("Zero", Vec::new()), |half, rest| {
            let bit = if rest & 1 == 1 {
                "TwicePlusOne"
            } else {
                "Twice"
            };
            kind(bit, vec![half])
        });
    kind("Of", vec![size, flag(layout.copy), flag(layout.freeze)])
}
