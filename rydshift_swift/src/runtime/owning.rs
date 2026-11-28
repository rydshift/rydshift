//! A function as the runtime's `Owning` of it.

use super::Runtime;
use crate::swift::{Argument, Expression, Literal, Statement, Type};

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

/// `pointer`, a function pointer, as the runtime's `Owning` a box of it is: its function, at its
/// address.
pub(crate) fn owning_of_pointer(pointer: Expression) -> Expression {
    Runtime::Owning.value().call_with(vec![
        Argument {
            label: None,
            value: pointer.clone().member("function"),
        },
        Argument {
            label: Some("address".to_owned()),
            value: pointer.member("address"),
        },
    ])
}

/// The function pointer `boxed`, the `Owning` a box or an assertion of one is, holds: its function at its address.
pub(crate) fn pointer_of_owning(boxed: &Expression) -> Expression {
    Runtime::FnPointer.value().call(vec![
        boxed.clone().member("address"),
        boxed.clone().member("function"),
    ])
}

/// The place of the function pointer `boxed` holds, of the Swift type `pointer`: a write through
/// it replaces the function and its address both.
pub(crate) fn pointer_place_of_owning(boxed: &Expression, pointer: Type) -> Expression {
    let written = "written".to_owned();
    Runtime::MutRef
        .value()
        .call_with(vec![
            Argument {
                label: Some("get".to_owned()),
                value: Expression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: pointer.clone(),
                    body: vec![Statement::Return(Some(pointer_of_owning(boxed)))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: Expression::Closure {
                    params: vec![(written.clone(), pointer)],
                    throws: None,
                    output: Type::unit(),
                    body: vec![
                        Statement::Assign {
                            target: boxed.clone().member("function"),
                            value: Expression::name(&written).member("function"),
                        },
                        Statement::Assign {
                            target: boxed.clone().member("address"),
                            value: Expression::name(&written).member("address"),
                        },
                    ],
                },
            },
        ])
        .member("value")
}
