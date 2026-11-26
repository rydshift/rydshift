//! The members of a converted forwarder: each requirement met by the impl's, what it takes and
//! gives that holds the form or a parameter of the trait the form holds otherwise crossed between
//! the two sides by what the code that handed a view registered (`iter/CrossedViews.swift`).

use super::super::IMPL;
use super::super::members::{impl_member, member_name};
use super::super::nested::{Leaves, Toward, bound_item, crossed, crossed_bound_item, impl_type};
use super::caller_form;
use crate::drops::glues::VALUE;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{Argument, Expression, Function as SwiftFunction, Statement, Type as SwiftType};

/// What a converted forwarder meets where what a requirement takes or gives holds the form in a
/// type nothing crosses.
const NESTED: &str = "a requirement that takes or gives a form of a type the caller holds otherwise inside a type nothing crosses, as the bound of a trait object's method";

/// `value` as `other`, through `via`, what the caller holds it as, by what the code that handed a
/// view registered of each with it.
fn converted(value: Expression, via: SwiftType, other: SwiftType) -> Expression {
    Expression::TypeName(Runtime::Viewed(Viewed::CrossedViews).ty(Vec::new()))
        .member("converted")
        .call_with(vec![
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

/// The leaves of a converted forwarder: the form, `Value`, which the impl takes as its own, and
/// each member of `crossed`, a parameter of the trait the form holds otherwise than the impl.
pub(super) struct FormLeaves<'leaves> {
    pub(super) crossed: &'leaves [String],
}

impl Leaves for FormLeaves<'_> {
    fn leaf<'ty>(&self, ty: &'ty SwiftType) -> Option<&'ty str> {
        member_name(ty)
            .filter(|name| *name == VALUE || self.crossed.iter().any(|held| held == name))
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
        let via = SwiftType::named(&caller_form(member), &[]);
        match toward {
            Toward::Impl => converted(value, via, impl_member(member)),
            Toward::Generic => converted(value, via, SwiftType::named(member, &[])),
        }
    }

    // A form's objects are the impl's own, which hold it as the impl does.
    fn crossed_object(
        &self,
        _value: Expression,
        _ty: &SwiftType,
        _toward: Toward,
    ) -> Option<Expression> {
        None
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

/// Whether `ty` is the runtime's `MutRef`, a place lent to the requirement.
fn lent_place(ty: &SwiftType) -> Option<&SwiftType> {
    match ty {
        SwiftType::Named { path, arguments }
            if path.len() == 2
                && path.first().is_some_and(|first| first == "RydshiftMirror")
                && path.get(1).is_some_and(|last| last == "MutRef") =>
        {
            arguments.first()
        }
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

/// The member of a converted forwarder that meets `requirement` by the impl's, each of `leaves`
/// crossed, or why it cannot.
pub(super) fn converted_member(
    requirement: &SwiftFunction,
    leaves: &FormLeaves<'_>,
) -> Result<SwiftFunction, &'static str> {
    let mut statements = Vec::new();
    let mut deferred = Vec::new();
    let mut arguments = Vec::new();
    for param in &requirement.params {
        let name = Expression::name(&param.name);
        let lent = format!("{}_lent", param.name);
        let argument = if !leaves.holds(&param.ty) {
            if param.inout {
                Expression::InOut(Box::new(name))
            } else {
                name
            }
        } else if param.inout || lent_place(&param.ty).is_some() {
            // A place of the form is lent as a place of it crossed, crossed back as the call
            // ends.
            let (place, held) = match lent_place(&param.ty) {
                Some(held) if !param.inout => (name.clone().member("value"), held.clone()),
                Some(_) | None => (name.clone(), param.ty.clone()),
            };
            let toward = crossed(place.clone(), &held, leaves, Toward::Impl)
                .flatten()
                .ok_or(NESTED)?;
            let lent_type = impl_type(&held, leaves);
            statements.push(Statement::Var {
                name: lent.clone(),
                ty: Some(lent_type.clone()),
                value: Some(toward),
            });
            let back = crossed(Expression::name(&lent), &held, leaves, Toward::Generic)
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
        } else {
            crossed(name, &param.ty, leaves, Toward::Impl)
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
    let given_back = if leaves.holds(&requirement.output) {
        crossed(called, &requirement.output, leaves, Toward::Generic)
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
