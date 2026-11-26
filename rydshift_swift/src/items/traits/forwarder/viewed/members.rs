//! The requirements of a view's forwarder: each the impl's, every value of a type that holds the
//! view or a member the two sides hold otherwise crossed to the impl, a place of one crossed back
//! as the call ends, and what the impl gives crossed back, the view given back viewed as the view
//! the requirement was handed, or, handed none, as the code that handed the view registered.

use super::super::IMPL;
use super::super::members::{impl_member, member_name};
use super::super::nested::{
    Leaves, Toward, bound_item, crossed, crossed_bound_item, crossing, impl_type,
};
use super::caller_name;
use super::objects::{ForwardedObject, crossed_object};
use crate::drops::glues::VALUE;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{
    Argument, Expression, Function as SwiftFunction, Literal, Statement, Type as SwiftType,
};

/// The generic parameter of a view's forwarder that is the caller's iterator.
pub(super) const SOURCE: &str = "Source";

/// The runtime's crossings of views, which the forwarder's requirements reach the impl through.
fn views() -> Expression {
    Expression::TypeName(Runtime::Viewed(Viewed::CrossedViews).ty(Vec::new()))
}

/// The call of the runtime's crossing `name` of `value`, of the caller's iterator `Source`.
fn of_source(name: &str, value: Expression, last: Argument) -> Expression {
    views().member(name).call_with(vec![
        Argument { label: None, value },
        Argument {
            label: None,
            value: Expression::Metatype(SwiftType::named(SOURCE, &[])),
        },
        last,
    ])
}

/// `value` as `other`, through `via`, what the caller holds it as, by what the code that handed
/// the view registered of each with it.
fn converted(value: Expression, via: SwiftType, other: SwiftType) -> Expression {
    views().member("converted").call_with(vec![
        Argument { label: None, value },
        Argument {
            label: Some("via".to_owned()),
            value: Expression::Metatype(via),
        },
        Argument {
            label: Some("as".to_owned()),
            value: Expression::Metatype(other),
        },
    ])
}

/// The leaves of a view's forwarder: the view, which the impl takes as what it takes of it and
/// gives back viewed as `holder` is, and the members of `crossed`, which the two sides hold
/// otherwise, crossed through what the caller holds them as, `Caller_<name>`, as the code that
/// handed the view registered; and the objects it crosses,
/// `objects`.
pub(super) struct ViewLeaves<'leaves> {
    pub(super) crossed: &'leaves [String],
    pub(super) holder: Option<&'leaves Expression>,
    pub(super) objects: &'leaves [ForwardedObject],
}

impl Leaves for ViewLeaves<'_> {
    fn leaf<'ty>(&self, ty: &'ty SwiftType) -> Option<&'ty str> {
        member_name(ty)
            .filter(|name| *name == VALUE || self.crossed.iter().any(|member| member == name))
    }

    fn expanded(&self, _ty: &SwiftType) -> Option<&SwiftType> {
        None
    }

    fn holds(&self, ty: &SwiftType) -> bool {
        if self.leaf(ty).is_some() || bound_item(ty).is_some() {
            return true;
        }
        let holds = |part: &SwiftType| self.holds(part);
        match ty {
            SwiftType::Named { arguments, .. } => arguments.iter().any(holds),
            SwiftType::Tuple(parts) | SwiftType::Opaque(parts) => parts.iter().any(holds),
            SwiftType::Metatype(inner) | SwiftType::Existential(inner) => holds(inner),
            SwiftType::Function {
                params,
                throws,
                output,
            } => params.iter().any(holds) || throws.as_deref().is_some_and(holds) || holds(output),
            SwiftType::Member {
                base, arguments, ..
            } => holds(base) || arguments.iter().any(holds),
            SwiftType::Conforming | SwiftType::Any => false,
        }
    }

    fn crossed_leaf(&self, value: Expression, member: &str, toward: Toward) -> Expression {
        match (member == VALUE, toward) {
            (true, Toward::Impl) => of_source(
                "taken",
                value,
                Argument {
                    label: Some("as".to_owned()),
                    value: Expression::Metatype(impl_member(VALUE)),
                },
            ),
            (true, Toward::Generic) => of_source(
                "given",
                value,
                Argument {
                    label: Some("from".to_owned()),
                    value: self
                        .holder
                        .cloned()
                        .unwrap_or(Expression::Literal(Literal::Nil)),
                },
            ),
            (false, Toward::Impl) => converted(
                value,
                SwiftType::named(&caller_name(member), &[]),
                impl_member(member),
            ),
            (false, Toward::Generic) => converted(
                value,
                SwiftType::named(&caller_name(member), &[]),
                SwiftType::named(member, &[]),
            ),
        }
    }

    fn crossed_object(
        &self,
        value: Expression,
        ty: &SwiftType,
        toward: Toward,
    ) -> Option<Expression> {
        crossed_object(value, ty, (self.objects, self), toward)
    }
    // An item of the view's, or of the form's, is held otherwise than the impl's.
    fn crossed_item(
        &self,
        value: Expression,
        ty: &SwiftType,
        toward: Toward,
    ) -> Option<Expression> {
        bound_item(ty).map(|bound| crossed_bound_item(value, bound, toward))
    }
}

/// Whether `ty` is `MutRef<Value>`, a place of a view lent to the requirement.
fn lends_view(ty: &SwiftType) -> bool {
    *ty == Runtime::MutRef.ty(vec![SwiftType::named(VALUE, &[])])
}

/// What `ty`, a type of one argument, holds: a `MutRef`'s place or a vector's element.
fn inner(ty: &SwiftType) -> Option<&SwiftType> {
    let SwiftType::Named { arguments, .. } = ty else {
        return None;
    };
    arguments.first()
}

/// Whether `ty` is the runtime's type `name`.
fn is_runtime(ty: &SwiftType, name: &str) -> bool {
    matches!(ty, SwiftType::Named { path, .. }
        if path.len() == 2 && path.first().is_some_and(|first| first == "RydshiftMirror")
            && path.get(1).is_some_and(|last| last == name))
}

/// The member of the forwarder that meets `requirement` by the impl's, the members of `crossed`
/// crossed as the view is and the objects of `objects` as their conformers, or why it cannot: a
/// type that holds what crosses in a type nothing crosses.
pub(super) fn viewed_member(
    requirement: &SwiftFunction,
    (crossed_members, objects): (&[String], &[ForwardedObject]),
) -> Result<SwiftFunction, &'static str> {
    const NESTED: &str = "a requirement that takes or gives the view of an iterator, or a type it names otherwise than the caller, inside a type nothing crosses";
    let value = SwiftType::named(VALUE, &[]);
    // The view a view given back is viewed as: the first the requirement takes or is lent.
    let holder: Option<Expression> = requirement.params.iter().find_map(|param| {
        let name = Expression::name(&param.name);
        if param.ty == value {
            Some(name)
        } else if lends_view(&param.ty) {
            Some(name.member("value"))
        } else {
            None
        }
    });
    let to_impl = ViewLeaves {
        crossed: crossed_members,
        holder: None,
        objects,
    };
    let to_generic = ViewLeaves {
        crossed: crossed_members,
        holder: holder.as_ref(),
        objects,
    };
    let mut statements = Vec::new();
    let mut deferred = Vec::new();
    let mut arguments = Vec::new();
    for param in &requirement.params {
        let name = Expression::name(&param.name);
        let lent = format!("{}_lent", param.name);
        let argument = if !to_impl.holds(&param.ty) {
            if param.inout {
                Expression::InOut(Box::new(name))
            } else {
                name
            }
        } else if lends_view(&param.ty) {
            // A place of a view is lent as what the impl takes of it, which the view takes back.
            statements.push(Statement::Let {
                name: lent.clone(),
                ty: None,
                value: Some(of_source(
                    "lent",
                    name,
                    Argument {
                        label: Some("as".to_owned()),
                        value: Expression::Metatype(impl_member(VALUE)),
                    },
                )),
            });
            deferred.push(Statement::Expression(
                Expression::name(&lent).member("1").call(Vec::new()),
            ));
            Expression::name(&lent).member("0")
        } else if param.inout || is_runtime(&param.ty, "MutRef") {
            // A place of what crosses is lent as a place of it crossed, crossed back as the call
            // ends.
            let (place, held) = if param.inout {
                (name.clone(), param.ty.clone())
            } else {
                (
                    name.clone().member("value"),
                    inner(&param.ty).ok_or(NESTED)?.clone(),
                )
            };
            let toward = crossed(place.clone(), &held, &to_impl, Toward::Impl)
                .flatten()
                .ok_or(NESTED)?;
            statements.push(Statement::Var {
                name: lent.clone(),
                ty: Some(impl_type(&held, &to_impl)),
                value: Some(toward),
            });
            let back = crossed(Expression::name(&lent), &held, &to_generic, Toward::Generic)
                .flatten()
                .ok_or(NESTED)?;
            deferred.push(Statement::Assign {
                target: place,
                value: back,
            });
            if param.inout {
                Expression::InOut(Box::new(Expression::name(&lent)))
            } else {
                let written = format!("{}_written", param.name);
                let lent_type = impl_type(&held, &to_impl);
                Expression::TypeName(Runtime::MutRef.ty(vec![lent_type.clone()])).call_with(vec![
                    Argument {
                        label: Some("get".to_owned()),
                        value: Expression::Closure {
                            params: Vec::new(),
                            throws: None,
                            output: lent_type.clone(),
                            body: vec![Statement::Return(Some(Expression::name(&lent)))],
                        },
                    },
                    Argument {
                        label: Some("set".to_owned()),
                        value: Expression::Closure {
                            params: vec![(written.clone(), lent_type)],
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
        } else if is_runtime(&param.ty, "Vec") {
            // A vector is the place of its elements, which the original takes back.
            let element = inner(&param.ty).ok_or(NESTED)?;
            let toward = crossed(name.clone(), &param.ty, &to_impl, Toward::Impl)
                .flatten()
                .ok_or(NESTED)?;
            statements.push(Statement::Let {
                name: lent.clone(),
                ty: None,
                value: Some(toward),
            });
            let back = crossing(element, &to_generic, Toward::Generic).ok_or(NESTED)?;
            deferred.push(Statement::Expression(
                name.member("takeBack")
                    .call(vec![Expression::name(&lent), back]),
            ));
            Expression::name(&lent)
        } else {
            crossed(name, &param.ty, &to_impl, Toward::Impl)
                .flatten()
                .ok_or(NESTED)?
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
    let given_back = if to_generic.holds(&requirement.output) {
        crossed(called, &requirement.output, &to_generic, Toward::Generic)
            .flatten()
            .ok_or(NESTED)?
    } else {
        called
    };
    if !deferred.is_empty() {
        statements.push(Statement::Defer(deferred));
    }
    statements.push(Statement::Return(Some(given_back)));
    Ok(SwiftFunction {
        body: Some(statements),
        ..requirement.clone()
    })
}
