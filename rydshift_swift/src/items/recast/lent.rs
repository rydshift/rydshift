//! A `&mut` generic code holds as a `MutRef` made what code that names the type holds it as, an
//! object of the runtime's or a `MutSlice`, and one of those made a `MutRef`.

use super::{runtime_arguments, swift_slice};
use crate::items::traits::erased_associated::erased_value;
use crate::runtime::Runtime;
use crate::swift::{Argument, Cast, Expression, Statement, Type as SwiftType};

/// `value`, of `from`, as `to`, where one of them is a `MutRef` and the other what a `&mut` of the
/// same type is where its name is known: none where they are not.
pub(super) fn recast_lent(
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
) -> Option<Expression> {
    match (
        runtime_arguments(from, Runtime::MutRef),
        runtime_arguments(to, Runtime::MutRef),
    ) {
        (Some([held]), None) => Some(
            if let Some([element]) = runtime_arguments(to, Runtime::MutSlice) {
                let slice = if *held == erased_value() {
                    value
                        .member("recast")
                        .call(vec![Expression::Metatype(swift_slice(element))])
                } else {
                    value
                };
                Runtime::MutSlice.value().call_labelled("slice", slice)
            } else {
                held_as(value.member("value"), held, to)
            },
        ),
        (None, Some([held])) => Some(if runtime_arguments(from, Runtime::MutSlice).is_some() {
            let place = value.member("genericPlace");
            if *held == erased_value() {
                place
                    .member("recast")
                    .call(vec![Expression::Metatype(erased_value())])
            } else {
                place
            }
        } else {
            object_place(value, from, held)
        }),
        (Some(_) | None, Some(_) | None) => None,
    }
}

/// `value`, which generic code holds as `held`, as the `object` it is.
fn held_as(value: Expression, held: &SwiftType, object: &SwiftType) -> Expression {
    if *held == erased_value() {
        Expression::Forced(Box::new(Expression::Cast {
            value: Box::new(value),
            ty: object.clone(),
            cast: Cast::Down,
        }))
    } else {
        value
    }
}

/// The `MutRef` of `value`, an object of the runtime's of `object`, whose place generic code
/// holds a value of as `held`: the object takes in place what is written to it.
fn object_place(value: Expression, object: &SwiftType, held: &SwiftType) -> Expression {
    if !matches!(value, Expression::Name(_)) {
        // The closures of the place name the object, which is made once.
        let name = "object";
        return Expression::Closure {
            params: vec![(name.to_owned(), object.clone())],
            throws: None,
            output: Runtime::MutRef.ty(vec![held.clone()]),
            body: vec![Statement::Return(Some(object_place(
                Expression::name(name),
                object,
                held,
            )))],
        }
        .call(vec![value]);
    }
    let replaced = |replacing: &str| {
        value
            .clone()
            .member("replace")
            .call_labelled("with", held_as(Expression::name(replacing), held, object))
    };
    let part = |label: &str, closure: Expression| Argument {
        label: Some(label.to_owned()),
        value: closure,
    };
    Runtime::MutRef.value().call_with(vec![
        part(
            "get",
            Expression::Closure {
                params: Vec::new(),
                throws: None,
                output: held.clone(),
                body: vec![Statement::Return(Some(value.clone()))],
            },
        ),
        part(
            "set",
            Expression::Closure {
                params: vec![("written".to_owned(), held.clone())],
                throws: None,
                output: SwiftType::unit(),
                body: vec![Statement::Let {
                    name: "_".to_owned(),
                    ty: None,
                    value: Some(replaced("written")),
                }],
            },
        ),
        part(
            "exchange",
            Expression::Closure {
                params: vec![("replacing".to_owned(), held.clone())],
                throws: None,
                output: held.clone(),
                body: vec![Statement::Return(Some(replaced("replacing")))],
            },
        ),
    ])
}
