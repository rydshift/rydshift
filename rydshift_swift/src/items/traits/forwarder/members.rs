//! The members of a forwarder: each requirement of the trait's protocol met by the impl's, the
//! value and each member that is its type read through what holds it.

use super::IMPL;
use super::nested::{
    Members, ProgramLeaves, Toward, crossed, crossing, impl_type, is_member, member_type,
};
use crate::drops::glues::VALUE;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Statement, Type as SwiftType,
};

/// The name of the member of the protocol `ty` names, as itself or as `Self`'s.
pub(super) fn member_name(ty: &SwiftType) -> Option<&str> {
    match ty {
        SwiftType::Named { path, arguments } if arguments.is_empty() => match path.as_slice() {
            [only] => Some(only),
            [owner, only] if owner == "Self" => Some(only),
            _ => None,
        },
        SwiftType::Member {
            base,
            name,
            arguments,
        } if arguments.is_empty() && **base == SwiftType::Conforming => Some(name),
        SwiftType::Named { .. }
        | SwiftType::Member { .. }
        | SwiftType::Tuple(_)
        | SwiftType::Opaque(_)
        | SwiftType::Metatype(_)
        | SwiftType::Existential(_)
        | SwiftType::Function { .. }
        | SwiftType::Conforming
        | SwiftType::Any => None,
    }
}

/// The member of the protocol `ty` is, where it is `Value` or one of `members`, which are the
/// value's type.
pub(super) fn self_member<'ty>(ty: &'ty SwiftType, members: &Members) -> Option<&'ty str> {
    let only = member_name(ty)?;
    let value = SwiftType::named(VALUE, &[]);
    (only == VALUE || member_type(members, only) == Some(&value)).then_some(only)
}

/// The member of the protocol a `MutRef` of which `ty` is, where it is `Value` or one of
/// `members`.
pub(super) fn lent_member<'ty>(ty: &'ty SwiftType, members: &Members) -> Option<&'ty str> {
    let SwiftType::Named { arguments, .. } = ty else {
        return None;
    };
    let [inner] = arguments.as_slice() else {
        return None;
    };
    (*ty == Runtime::MutRef.ty(arguments.clone()))
        .then(|| self_member(inner, members))
        .flatten()
}

/// Whether `ty` names the protocol's `Value`, or one of `members`, anywhere in it.
pub(super) fn names_value(ty: &SwiftType, members: &Members) -> bool {
    let names = |part: &SwiftType| names_value(part, members);
    match ty {
        SwiftType::Named { arguments, .. } => {
            member_name(ty).is_some_and(|only| only == VALUE || is_member(members, only))
                || arguments.iter().any(names)
        }
        SwiftType::Tuple(parts) | SwiftType::Opaque(parts) => parts.iter().any(names),
        SwiftType::Metatype(inner) | SwiftType::Existential(inner) => names(inner),
        SwiftType::Function {
            params,
            throws,
            output,
        } => params.iter().any(names) || throws.as_deref().is_some_and(names) || names(output),
        SwiftType::Member {
            base, arguments, ..
        } => {
            member_name(ty).is_some_and(|only| only == VALUE || is_member(members, only))
                || names(base)
                || arguments.iter().any(names)
        }
        SwiftType::Conforming | SwiftType::Any => false,
    }
}

/// The impl's member `name`, `Impl.name`.
pub(super) fn impl_member(name: &str) -> SwiftType {
    SwiftType::named(IMPL, &[name])
}

/// Whether a value of `ty` crosses back to generic code from the impl when a requirement takes it:
/// a place of it, or a vector, which is the place of its elements, that holds the value's type.
fn given_back(ty: &SwiftType, inout: bool, members: &Members) -> bool {
    let place = inout
        || matches!(ty, SwiftType::Named { path, .. }
            if path.as_slice() == ["RydshiftMirror", "MutRef"] || path.as_slice() == ["RydshiftMirror", "Vec"]);
    place && names_value(ty, members)
}

/// Whether `requirement` gives generic code a value of the value's type without being handed one
/// to make it as, which the forwarder makes the function of by its maker.
pub(super) fn makes_value(requirement: &SwiftFunction, members: &Members) -> bool {
    let gives = names_value(&requirement.output, members)
        || requirement.params.iter().any(|param| {
            self_member(&param.ty, members).is_none()
                && lent_member(&param.ty, members).is_none()
                && given_back(&param.ty, param.inout, members)
        });
    gives
        && !requirement.params.iter().any(|param| {
            self_member(&param.ty, members).is_some() || lent_member(&param.ty, members).is_some()
        })
}

/// The member of the forwarder that meets `requirement` by the impl's: a value of `Value` read
/// through its holder, a `MutRef` of one the place the holder holds, one taken `inout` written
/// back to that place however the call ends, and a value of `Self` given back made a function as
/// the holder it was handed was, or by the maker where it was handed none. None where it takes or
/// gives `Value` any other way.
pub(super) fn forwarded_member(
    requirement: &SwiftFunction,
    members: &Members,
) -> Option<Declaration> {
    let read_as = |member: &str| vec![Expression::Metatype(impl_member(member))];
    let mut statements = Vec::new();
    let mut arguments = Vec::new();
    // The holder a value given back is made a function as: that of the first value of the type
    // the requirement takes, or of the place of one it is lent.
    let holder: Option<Expression> = requirement.params.iter().find_map(|param| {
        let name = Expression::name(&param.name);
        if self_member(&param.ty, members).is_some() {
            Some(name)
        } else if lent_member(&param.ty, members).is_some() {
            Some(name.member("value"))
        } else {
            None
        }
    });
    let mut deferred = Vec::new();
    let to_impl_leaves = ProgramLeaves {
        members,
        holder: None,
    };
    let to_generic_leaves = ProgramLeaves {
        members,
        holder: holder.as_ref(),
    };
    for param in &requirement.params {
        let name = Expression::name(&param.name);
        let taken = self_member(&param.ty, members);
        let lent = lent_member(&param.ty, members);
        let argument = if let Some(member) = taken
            && param.inout
        {
            let place = format!("{}_place", param.name);
            let held = format!("{}_held", param.name);
            statements.push(Statement::Let {
                name: place.clone(),
                ty: None,
                value: Some(name.clone().member("programPlace").call(read_as(member))),
            });
            statements.push(Statement::Var {
                name: held.clone(),
                ty: None,
                value: Some(Expression::name(&place).member("value")),
            });
            statements.push(Statement::Defer(vec![Statement::Assign {
                target: Expression::name(&place).member("value"),
                value: Expression::name(&held),
            }]));
            Expression::InOut(Box::new(Expression::name(&held)))
        } else if let Some(member) = taken {
            name.member("programValue").call(read_as(member))
        } else if let Some(member) = lent {
            name.member("value")
                .member("programPlace")
                .call(read_as(member))
        } else if names_value(&param.ty, members) {
            // A value of a type that holds the value's type crosses to the impl, and what the
            // impl may have changed of it back, however the call ends.
            let lent = format!("{}_lent", param.name);
            if param.inout || is_named(&param.ty, &["RydshiftMirror", "MutRef"]) {
                let (place, held_type) = if param.inout {
                    (name.clone(), param.ty.clone())
                } else {
                    (name.clone().member("value"), lent_inner(&param.ty)?.clone())
                };
                let to_impl = crossed(place.clone(), &held_type, &to_impl_leaves, Toward::Impl)??;
                statements.push(Statement::Var {
                    name: lent.clone(),
                    ty: Some(impl_type(&held_type, &to_impl_leaves)),
                    value: Some(to_impl),
                });
                let back = crossed(
                    Expression::name(&lent),
                    &held_type,
                    &to_generic_leaves,
                    Toward::Generic,
                )??;
                deferred.push(Statement::Assign {
                    target: place,
                    value: back,
                });
                if param.inout {
                    Expression::InOut(Box::new(Expression::name(&lent)))
                } else {
                    let written = format!("{}_written", param.name);
                    Expression::TypeName(
                        Runtime::MutRef.ty(vec![impl_type(&held_type, &to_impl_leaves)]),
                    )
                    .call_with(vec![
                        Argument {
                            label: Some("get".to_owned()),
                            value: Expression::Closure {
                                params: Vec::new(),
                                throws: None,
                                output: impl_type(&held_type, &to_impl_leaves),
                                body: vec![Statement::Return(Some(Expression::name(&lent)))],
                            },
                        },
                        Argument {
                            label: Some("set".to_owned()),
                            value: Expression::Closure {
                                params: vec![(
                                    written.clone(),
                                    impl_type(&held_type, &to_impl_leaves),
                                )],
                                throws: None,
                                output: SwiftType::unit(),
                                body: vec![Statement::Assign {
                                    target: Expression::name(&lent),
                                    value: Expression::name(&written),
                                }],
                            },
                        },
                    ])
                }
            } else if is_named(&param.ty, &["RydshiftMirror", "Vec"]) {
                // A vector is the place of its elements, which the original takes back.
                let to_impl = crossed(name.clone(), &param.ty, &to_impl_leaves, Toward::Impl)??;
                statements.push(Statement::Let {
                    name: lent.clone(),
                    ty: None,
                    value: Some(to_impl),
                });
                let element = lent_inner(&param.ty)?;
                let back = crossing(element, &to_generic_leaves, Toward::Generic)?;
                deferred.push(Statement::Expression(
                    name.clone()
                        .member("takeBack")
                        .call(vec![Expression::name(&lent), back]),
                ));
                Expression::name(&lent)
            } else {
                crossed(name.clone(), &param.ty, &to_impl_leaves, Toward::Impl)??
            }
        } else if param.inout {
            Expression::InOut(Box::new(name))
        } else {
            name
        };
        arguments.push(Argument {
            label: param.label.clone(),
            value: argument,
        });
    }
    let called = Expression::TypeName(SwiftType::named(IMPL, &[]))
        .member(&requirement.name)
        .call_with(arguments);
    let called = if requirement.throws.is_some() {
        called.tried()
    } else {
        called
    };
    let given = crossed(
        called.clone(),
        &requirement.output,
        &to_generic_leaves,
        Toward::Generic,
    )?
    .unwrap_or(called);
    if !deferred.is_empty() {
        statements.push(Statement::Defer(deferred));
    }
    statements.push(Statement::Return(Some(given)));
    Some(Declaration::Function(SwiftFunction {
        body: Some(statements),
        ..requirement.clone()
    }))
}

/// Whether `ty` is the type at `path`.
fn is_named(ty: &SwiftType, path: &[&str]) -> bool {
    matches!(ty, SwiftType::Named { path: named, .. } if named.iter().map(String::as_str).eq(path.iter().copied()))
}

/// What `ty`, a type of one argument, holds: a `MutRef`'s place or a vector's element.
fn lent_inner(ty: &SwiftType) -> Option<&SwiftType> {
    let SwiftType::Named { arguments, .. } = ty else {
        return None;
    };
    arguments.first()
}
