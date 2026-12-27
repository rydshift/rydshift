//! A value one side of a call holds as another type than the other side does, where the two are
//! the same type but for leaves the one holds as another: `Any` where generic code holds a value
//! of an associated type generic over parameters of its own and an impl's method the impl's type,
//! or an associated type of an erased witness and of the impl's it forwards to. Each is made of
//! the other part by part, each leaf by Swift's cast, which holds a value of the other's. A
//! value in a place both sides reach, what a `&mut` refers to, is made with each object of the
//! runtime's in it a view of the other's, each of whose changes is made that one's too
//! (`Crossing::Placed`, the runtime's `Placing.swift`).

mod held;
mod keyed;
mod lent;
mod owning;
mod streams;

use std::cell::Cell;

use rydshift_ir::types::Type;

use crate::items::traits::erased_associated::erased_value;
use crate::runtime::{MODULE, Runtime};
use crate::swift::{Argument, Expression, Statement, Thrown, Throws, Type as SwiftType};
pub(crate) use held::holds_two_way_view;
use held::recast_held;
use keyed::recast_keyed;
use lent::{recast_lent, recast_slice};
use owning::recast_owning;
use streams::recast_stream;

/// The runtime's types that hold values of their one argument, each made again of them crossed:
/// a vector, a deque and a box, by `crossed`, and in a place by `placed`.
const CROSSED: [Runtime; 3] = [Runtime::Vec, Runtime::VecDeque, Runtime::Box];

/// How a value crosses: moved, a value of its own, or in a place both sides reach, where each
/// object of the runtime's it holds is made a view of the other's, each of whose changes is made
/// that one's too, and one made so crosses back as the one it is a view of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Crossing {
    Moved,
    Placed,
}

impl Crossing {
    /// How a value of `ty`, a type a method takes or gives, crosses: in a place where it holds a
    /// `&mut`, whose objects of the runtime's each side reaches as one, as a `&mut` of a vector
    /// is the vector itself.
    pub(crate) fn of(ty: &Type) -> Crossing {
        let holds = Cell::new(false);
        ty.replaced(&|part| {
            if matches!(part, Type::Reference { mutable: true, .. }) {
                holds.set(true);
            }
            None
        });
        if holds.get() {
            Crossing::Placed
        } else {
            Crossing::Moved
        }
    }
}

/// Whether a value of `from` is one of `to` by Swift's cast, where the two are leaves each side
/// holds as another type.
pub(crate) type Leaf<'leaf> = &'leaf dyn Fn(&SwiftType, &SwiftType) -> bool;

/// How a value of a type `recast` knows no shape of, as a struct or an enum of the crate's, is
/// made of the other's: none where the caller makes none.
pub(crate) trait Remade {
    fn remade(
        &self,
        value: Expression,
        types: (&SwiftType, &SwiftType),
        leaf: Leaf<'_>,
        crossing: Crossing,
    ) -> Option<Expression>;

    /// A borrow the caller holds by value made the `MutRef` of where it lies, as the caller's code
    /// places it: none where the caller places none, and `recast_lent` makes it.
    fn lent(&self, _value: Expression, _types: (&SwiftType, &SwiftType)) -> Option<Expression> {
        None
    }
}

/// What makes no value of a type `recast` knows no shape of.
struct Unmade;

impl Remade for Unmade {
    fn remade(
        &self,
        _: Expression,
        _: (&SwiftType, &SwiftType),
        _: Leaf<'_>,
        _: Crossing,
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
        | SwiftType::Any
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
        | SwiftType::Any
        | SwiftType::Existential(_)
        | SwiftType::Opaque(_)
        | SwiftType::Member { .. } => None,
    }
}

/// Swift's slice of an array of `element`.
fn swift_slice(element: &SwiftType) -> SwiftType {
    SwiftType::Named {
        path: vec!["Swift".to_owned(), "ArraySlice".to_owned()],
        arguments: vec![element.clone()],
    }
}

/// Whether reading `value` again does nothing over: a variable, or a part of one.
fn settled(value: &Expression) -> bool {
    match value {
        Expression::Name(_) => true,
        Expression::Member(base, _) => settled(base),
        _ => false,
    }
}

/// A closure that makes a value of `from` one of `to`, where they differ, crossing as `crossing`.
fn each(
    from: &SwiftType,
    to: &SwiftType,
    leaf: Leaf<'_>,
    remade: &dyn Remade,
    crossing: Crossing,
) -> Option<Expression> {
    let part = Expression::name("part");
    Some(Expression::Closure {
        params: vec![("part".to_owned(), from.clone())],
        throws: None,
        output: to.clone(),
        body: vec![Statement::Return(Some(recast_crossing(
            part,
            (from, to),
            leaf,
            remade,
            crossing,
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
    recast_crossing(value, (from, to), leaf, remade, Crossing::Moved)
}

/// `recast_through`, of a value that crosses as `crossing`.
pub(crate) fn recast_crossing(
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
    crossing: Crossing,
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
        // One a call makes is made once, whatever its parts are read by.
        if !settled(&value) {
            let bound = Expression::name("parts");
            let made = recast_crossing(bound, (from, to), leaf, remade, crossing)?;
            let binding = Expression::Closure {
                params: vec![("parts".to_owned(), from.clone())],
                throws: None,
                output: to.clone(),
                body: vec![Statement::Return(Some(made))],
            };
            return Some(binding.call(vec![value]));
        }
        let mut parts = Vec::new();
        for (index, (from, to)) in froms.iter().zip(tos).enumerate() {
            parts.push(recast_crossing(
                value.clone().member(&index.to_string()),
                (from, to),
                leaf,
                remade,
                crossing,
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
    // A function pointer is the same pointer of its function recast, at the same address.
    if let (Some([from]), Some([to])) = (
        runtime_arguments(from, Runtime::FnPointer),
        runtime_arguments(to, Runtime::FnPointer),
    ) {
        let function = recast_crossing(
            Expression::name("function"),
            (from, to),
            leaf,
            remade,
            crossing,
        )?;
        return Some(value.member("adapted").call(vec![Expression::Closure {
            params: vec![("function".to_owned(), from.clone())],
            throws: None,
            output: to.clone(),
            body: vec![Statement::Return(Some(function))],
        }]));
    }
    if let Some(owning) = recast_owning(value.clone(), (from, to), leaf, remade) {
        return owning;
    }
    // An optional and an array of Swift's map what they hold.
    for name in ["Optional", "Array"] {
        if let (Some([from]), Some([to])) = (swift_arguments(from, name), swift_arguments(to, name))
        {
            return Some(
                value
                    .member("map")
                    .call(vec![each(from, to, leaf, remade, crossing)?]),
            );
        }
    }
    for runtime in CROSSED {
        if let (Some([from]), Some([to])) = (
            runtime_arguments(from, runtime),
            runtime_arguments(to, runtime),
        ) {
            return Some(match crossing {
                Crossing::Moved => value
                    .member("crossed")
                    .call(vec![each(from, to, leaf, remade, crossing)?]),
                // What the other side changes in the object is made this side's too, each
                // element made back as a value moved into it.
                Crossing::Placed => value.member("placed").call(vec![
                    each(from, to, leaf, remade, crossing)?,
                    each(to, from, leaf, remade, Crossing::Moved)?,
                ]),
            });
        }
    }
    let element = |from: &SwiftType, to: &SwiftType| each(from, to, leaf, remade, crossing);
    let back = |from: &SwiftType, to: &SwiftType| each(from, to, leaf, remade, Crossing::Moved);
    if let Some(sliced) = recast_slice(value.clone(), (from, to), (&element, &back)) {
        return sliced;
    }
    // A `Cow` is one of either form of what it holds.
    if let (Some([from_lent, from_owned]), Some([to_lent, to_owned])) = (
        runtime_arguments(from, Runtime::Cow),
        runtime_arguments(to, Runtime::Cow),
    ) {
        return Some(value.member("crossed").call(vec![
            element(from_lent, to_lent)?,
            element(from_owned, to_owned)?,
        ]));
    }
    if let Some(keyed) = recast_keyed(value.clone(), (from, to), leaf, remade, crossing) {
        return keyed;
    }
    if let Some(held) = recast_held(value.clone(), (from, to), leaf, remade, crossing) {
        return held;
    }
    if let Some(stream) = recast_stream(value.clone(), (from, to), leaf, remade, crossing) {
        return stream;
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
                .call(vec![each(from_ok, to_ok, leaf, remade, crossing)?])
        };
        return Some(if from_err == to_err {
            mapped
        } else {
            mapped
                .member("mapErr")
                .call(vec![each(from_err, to_err, leaf, remade, crossing)?])
        });
    }
    // A `&mut` is the same place read as the other type: by Swift's cast where that makes each
    // value of the one the other's, and otherwise each read made as a value in the place, whose
    // objects are views of the place's, and each write made back.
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
        let read = recast_crossing(
            Expression::name("held"),
            (from, to),
            leaf,
            remade,
            Crossing::Placed,
        )?;
        let written = recast_through(Expression::name("written"), to, from, leaf, remade)?;
        let through = |name: &str, (from, to): (&SwiftType, &SwiftType), made: Expression| {
            Expression::Closure {
                params: vec![(name.to_owned(), from.clone())],
                throws: None,
                output: to.clone(),
                body: vec![Statement::Return(Some(made))],
            }
        };
        return Some(value.member("crossed").call(vec![
            through("held", (from, to), read),
            through("written", (to, from), written),
        ]));
    }
    if let Some(lent) = remade
        .lent(value.clone(), (from, to))
        .or_else(|| recast_lent(value.clone(), (from, to)))
    {
        return Some(lent);
    }
    remade.remade(value, (from, to), leaf, crossing)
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
