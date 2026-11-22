//! A value one side of a call holds as another type than the other side does, where the two are
//! the same type but for leaves the one holds as another: `Any` where generic code holds a value
//! of an associated type generic over parameters of its own and an impl's method the impl's type,
//! or an associated type of an erased witness and of the impl's it forwards to. Each is made of
//! the other part by part, each leaf by Swift's cast, which holds a value of the other's.

use crate::items::traits::erased_associated::erased_value;
use crate::runtime::{MODULE, Runtime};
use crate::swift::{Argument, Expression, Statement, Thrown, Throws, Type as SwiftType};

/// The runtime's types that hold values of their one argument, each made again of them crossed:
/// a vector and a deque, by `crossed`.
const CROSSED: [Runtime; 2] = [Runtime::Vec, Runtime::VecDeque];

/// Whether a value of `from` is one of `to` by Swift's cast, where the two are leaves each side
/// holds as another type.
pub(crate) type Leaf<'leaf> = &'leaf dyn Fn(&SwiftType, &SwiftType) -> bool;

/// How a value of a type `recast` knows no shape of, as a struct or an enum of the crate's, is
/// made of the other's: none where the caller makes none.
pub(crate) trait Remade {
    fn remade(
        &self,
        value: Expression,
        from: &SwiftType,
        to: &SwiftType,
        leaf: Leaf<'_>,
    ) -> Option<Expression>;
}

/// What makes no value of a type `recast` knows no shape of.
struct Unmade;

impl Remade for Unmade {
    fn remade(
        &self,
        _: Expression,
        _: &SwiftType,
        _: &SwiftType,
        _: Leaf<'_>,
    ) -> Option<Expression> {
        None
    }
}

/// The leaves of a requirement's type that generic code holds as `Any`.
pub(crate) fn erased_leaf(from: &SwiftType, _: &SwiftType) -> bool {
    *from == erased_value()
}

/// Whether `required`, a type a requirement takes or gives, is `own`, the method's, with `Any`
/// in place of some of what `own` holds.
pub(crate) fn erased_form(required: &SwiftType, own: &SwiftType) -> bool {
    required != own && recast(Expression::name("value"), required, own, &erased_leaf).is_some()
}

/// Whether `ty` is the runtime's `runtime`, and what it is generic at.
pub(crate) fn runtime_arguments(ty: &SwiftType, runtime: Runtime) -> Option<&[SwiftType]> {
    match ty {
        SwiftType::Named { path, arguments } if matches!(path.as_slice(), [module, name] if module == MODULE && name == runtime.as_str()) => {
            Some(arguments)
        }
        SwiftType::Named { .. }
        | SwiftType::Tuple(_)
        | SwiftType::Metatype(_)
        | SwiftType::Function { .. }
        | SwiftType::Conforming
        | SwiftType::Existential(_)
        | SwiftType::Opaque(_)
        | SwiftType::Member { .. } => None,
    }
}

/// Whether `ty` is Swift's `name`, and what it is generic at.
pub(crate) fn swift_arguments<'ty>(ty: &'ty SwiftType, name: &str) -> Option<&'ty [SwiftType]> {
    match ty {
        SwiftType::Named { path, arguments } if matches!(path.as_slice(), [module, named] if module == "Swift" && named == name) => {
            Some(arguments)
        }
        SwiftType::Named { .. }
        | SwiftType::Tuple(_)
        | SwiftType::Metatype(_)
        | SwiftType::Function { .. }
        | SwiftType::Conforming
        | SwiftType::Existential(_)
        | SwiftType::Opaque(_)
        | SwiftType::Member { .. } => None,
    }
}

/// A closure that makes a value of `from` one of `to`, where they differ.
fn each(
    from: &SwiftType,
    to: &SwiftType,
    leaf: Leaf<'_>,
    remade: &dyn Remade,
) -> Option<Expression> {
    let part = Expression::name("part");
    Some(Expression::Closure {
        params: vec![("part".to_owned(), from.clone())],
        throws: None,
        output: to.clone(),
        body: vec![Statement::Return(Some(recast_through(
            part, from, to, leaf, remade,
        )?))],
    })
}

/// `value`, of `from`, as `to`, where the two are the same type but for leaves `leaf` says Swift
/// casts: none where they differ otherwise.
pub(crate) fn recast(
    value: Expression,
    from: &SwiftType,
    to: &SwiftType,
    leaf: Leaf<'_>,
) -> Option<Expression> {
    recast_through(value, from, to, leaf, &Unmade)
}

/// `recast`, where `remade` makes a value of a type it knows no shape of.
pub(crate) fn recast_through(
    value: Expression,
    from: &SwiftType,
    to: &SwiftType,
    leaf: Leaf<'_>,
    remade: &dyn Remade,
) -> Option<Expression> {
    if from == to {
        return Some(value);
    }
    // Any value is one of `Any`, which holds it.
    if *to == erased_value() {
        return Some(value);
    }
    if leaf(from, to) {
        return Some(Expression::Forced(Box::new(Expression::Cast {
            value: Box::new(value),
            ty: to.clone(),
            cast: crate::swift::Cast::Down,
        })));
    }
    if let (SwiftType::Tuple(froms), SwiftType::Tuple(tos)) = (from, to)
        && froms.len() == tos.len()
    {
        let mut parts = Vec::new();
        for (index, (from, to)) in froms.iter().zip(tos).enumerate() {
            parts.push(recast_through(
                value.clone().member(&index.to_string()),
                from,
                to,
                leaf,
                remade,
            )?);
        }
        return Some(Expression::Tuple(parts));
    }
    // A function is called through one of the other's parameters and result, each made the
    // function's from what the other's caller hands and back.
    if let (
        SwiftType::Function {
            params: froms,
            throws: from_throws,
            output: from_output,
        },
        SwiftType::Function {
            params: tos,
            throws: to_throws,
            output: to_output,
        },
    ) = (from, to)
        && froms.len() == tos.len()
        && from_throws == to_throws
    {
        let mut params = Vec::new();
        let mut arguments = Vec::new();
        for (position, (from, to)) in froms.iter().zip(tos).enumerate() {
            let name = format!("handed{position}");
            arguments.push(recast_through(
                Expression::name(&name),
                to,
                from,
                leaf,
                remade,
            )?);
            params.push((name, to.clone()));
        }
        let called = value.call(arguments);
        let called = if from_throws.is_some() {
            called.tried()
        } else {
            called
        };
        return Some(Expression::Closure {
            params,
            throws: to_throws.as_ref().map(|thrown| Throws {
                ty: (**thrown).clone(),
                thrown: Thrown::Panic,
            }),
            output: (**to_output).clone(),
            body: vec![Statement::Return(Some(recast_through(
                called,
                from_output,
                to_output,
                leaf,
                remade,
            )?))],
        });
    }
    // An optional and an array of Swift's map what they hold.
    for name in ["Optional", "Array"] {
        if let (Some([from]), Some([to])) = (swift_arguments(from, name), swift_arguments(to, name))
        {
            return Some(
                value
                    .member("map")
                    .call(vec![each(from, to, leaf, remade)?]),
            );
        }
    }
    for runtime in CROSSED {
        if let (Some([from]), Some([to])) = (
            runtime_arguments(from, runtime),
            runtime_arguments(to, runtime),
        ) {
            return Some(
                value
                    .member("crossed")
                    .call(vec![each(from, to, leaf, remade)?]),
            );
        }
    }
    // A box is made again around what it holds.
    if let (Some([from]), Some([to])) = (
        runtime_arguments(from, Runtime::Box),
        runtime_arguments(to, Runtime::Box),
    ) {
        let held = recast_through(value.member("value"), from, to, leaf, remade)?;
        return Some(Runtime::Box.value().call(vec![held]));
    }
    // A result maps what it holds either way.
    if let (Some([from_ok, from_err]), Some([to_ok, to_err])) = (
        runtime_arguments(from, Runtime::RustResult),
        runtime_arguments(to, Runtime::RustResult),
    ) {
        let mapped = if from_ok == to_ok {
            value
        } else {
            value
                .member("map")
                .call(vec![each(from_ok, to_ok, leaf, remade)?])
        };
        return Some(if from_err == to_err {
            mapped
        } else {
            mapped
                .member("mapErr")
                .call(vec![each(from_err, to_err, leaf, remade)?])
        });
    }
    // A `&mut` is the same place read as the other type: by Swift's cast where that makes each
    // value of the one the other's, and otherwise each read made and each write made back.
    if let (Some([from]), Some([to])) = (
        runtime_arguments(from, Runtime::MutRef),
        runtime_arguments(to, Runtime::MutRef),
    ) {
        if cast(from, to, leaf) {
            return Some(
                value
                    .member("recast")
                    .call(vec![Expression::Metatype(to.clone())]),
            );
        }
        let read = recast_through(value.clone().member("value"), from, to, leaf, remade)?;
        let written = recast_through(Expression::name("written"), to, from, leaf, remade)?;
        return Some(Runtime::MutRef.value().call_with(vec![
            Argument {
                label: Some("get".to_owned()),
                value: Expression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: to.clone(),
                    body: vec![Statement::Return(Some(read))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: Expression::Closure {
                    params: vec![("written".to_owned(), to.clone())],
                    throws: None,
                    output: SwiftType::unit(),
                    body: vec![Statement::Assign {
                        target: value.member("value"),
                        value: written,
                    }],
                },
            },
        ]));
    }
    remade.remade(value, from, to, leaf)
}

/// Whether Swift's own cast makes each value of `from` one of `to`, where they differ at leaves:
/// through optionals, arrays and tuples, which it casts part by part.
pub(crate) fn cast(from: &SwiftType, to: &SwiftType, leaf: Leaf<'_>) -> bool {
    if from == to || *to == erased_value() || leaf(from, to) {
        return true;
    }
    if let (SwiftType::Tuple(froms), SwiftType::Tuple(tos)) = (from, to) {
        return froms.len() == tos.len()
            && froms.iter().zip(tos).all(|(from, to)| cast(from, to, leaf));
    }
    ["Optional", "Array"].iter().any(|name| {
        matches!(
            (swift_arguments(from, name), swift_arguments(to, name)),
            (Some([from]), Some([to])) if cast(from, to, leaf)
        )
    })
}

/// A `&mut` of the local variable `inner`, of `ty`.
pub(crate) fn lent_place(inner: &str, ty: SwiftType) -> Expression {
    Runtime::MutRef.value().call_with(vec![
        Argument {
            label: Some("get".to_owned()),
            value: Expression::Closure {
                params: Vec::new(),
                throws: None,
                output: ty.clone(),
                body: vec![Statement::Return(Some(Expression::name(inner)))],
            },
        },
        Argument {
            label: Some("set".to_owned()),
            value: Expression::Closure {
                params: vec![("written".to_owned(), ty)],
                throws: None,
                output: SwiftType::unit(),
                body: vec![Statement::Assign {
                    target: Expression::name(inner),
                    value: Expression::name("written"),
                }],
            },
        },
    ])
}
