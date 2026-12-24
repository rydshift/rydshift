//! A boxed closure, the runtime's `Owning`, as one of the other side's: one whose function calls
//! the original's, each argument it is handed made the original's and its result made back, and
//! that drops the original once.

use super::{Leaf, Remade, recast_through, runtime_arguments};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};

/// `value`, an `Owning` of `from`, as one of `to`. None where either is no `Owning` of the same
/// arity, and Some(None) where a part has no recast.
pub(super) fn recast_owning(
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
) -> Option<Option<Expression>> {
    let (Some(froms), Some(tos)) = (
        runtime_arguments(from, Runtime::Owning),
        runtime_arguments(to, Runtime::Owning),
    ) else {
        return None;
    };
    let (Some((from_output, from_params)), Some((to_output, to_params))) =
        (froms.split_last(), tos.split_last())
    else {
        return None;
    };
    if from_params.len() != to_params.len() {
        return None;
    }
    let original = Expression::name("original");
    let mut params = Vec::new();
    let mut arguments = Vec::new();
    for (position, (from, to)) in from_params.iter().zip(to_params).enumerate() {
        let name = format!("handed{position}");
        let Some(handed) = recast_through(Expression::name(&name), to, from, leaf, remade) else {
            return Some(None);
        };
        arguments.push(handed);
        params.push((name, to.clone()));
    }
    let called = original.clone().member("call").call(arguments).tried();
    let Some(given) = recast_through(called, from_output, to_output, leaf, remade) else {
        return Some(None);
    };
    let function = Expression::Closure {
        params,
        throws: Some(panics()),
        output: to_output.clone(),
        body: vec![Statement::Return(Some(given))],
    };
    let dropped = Expression::Closure {
        params: Vec::new(),
        throws: Some(panics()),
        output: SwiftType::unit(),
        body: vec![Statement::Expression(
            original.member("drop").call(Vec::new()).tried(),
        )],
    };
    let made = Expression::TypeName(to.clone()).call_with(vec![
        Argument {
            label: None,
            value: function,
        },
        Argument {
            label: Some("drop".to_owned()),
            value: dropped,
        },
    ]);
    // The original is named once, so what it is evaluated as is read once.
    let wrapped = Expression::Closure {
        params: vec![("original".to_owned(), from.clone())],
        throws: None,
        output: to.clone(),
        body: vec![Statement::Return(Some(made))],
    };
    Some(Some(wrapped.call(vec![value])))
}
