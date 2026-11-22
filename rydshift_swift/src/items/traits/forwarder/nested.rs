//! A value of a type that holds a type a forwarder crosses, taken or given by a requirement it
//! meets: each value of that type crossed as the forwarder's leaves say (`Leaves`), inside an
//! optional, a result, a vector, a box, an array or a tuple. A program value's forwarder reads
//! the value through what holds it toward the impl and makes the function of it toward generic
//! code (`ProgramLeaves`); a view's crosses the view and the members its bound names otherwise
//! (`viewed.rs`).

use super::MAKING;
use super::members::{impl_member, member_name, names_value, self_member};
use crate::drops::glues::VALUE;
use crate::swift::{Expression, Statement, Type as SwiftType};

/// The members of a trait's protocol that hold the value's type, each by its name and its type as
/// generic code writes it, the value's type itself `Value`.
pub(crate) type Members = Vec<(String, SwiftType)>;

/// The type generic code gives the member `name`, where it is one of `members`.
pub(super) fn member_type<'members>(
    members: &'members Members,
    name: &str,
) -> Option<&'members SwiftType> {
    members
        .iter()
        .find(|(member, _)| member == name)
        .map(|(_, ty)| ty)
}

/// Whether `name` is one of `members`.
pub(super) fn is_member(members: &Members, name: &str) -> bool {
    member_type(members, name).is_some()
}

/// `ty` with each `from` in it `to`.
pub(crate) fn replaced_type(ty: &SwiftType, from: &SwiftType, to: &SwiftType) -> SwiftType {
    if ty == from {
        return to.clone();
    }
    let each = |parts: &[SwiftType]| {
        parts
            .iter()
            .map(|part| replaced_type(part, from, to))
            .collect()
    };
    match ty {
        SwiftType::Named { path, arguments } => SwiftType::Named {
            path: path.clone(),
            arguments: each(arguments),
        },
        SwiftType::Tuple(parts) => SwiftType::Tuple(each(parts)),
        SwiftType::Opaque(parts) => SwiftType::Opaque(each(parts)),
        SwiftType::Metatype(inner) => SwiftType::Metatype(Box::new(replaced_type(inner, from, to))),
        SwiftType::Existential(inner) => {
            SwiftType::Existential(Box::new(replaced_type(inner, from, to)))
        }
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params),
            throws: throws.clone(),
            output: Box::new(replaced_type(output, from, to)),
        },
        SwiftType::Member {
            base,
            name,
            arguments,
        } => SwiftType::Member {
            base: Box::new(replaced_type(base, from, to)),
            name: name.clone(),
            arguments: each(arguments),
        },
        SwiftType::Conforming => SwiftType::Conforming,
    }
}

/// The member of `members` that `ty` names and that holds the value's type inside another, with
/// that type.
fn expanded_member<'members>(
    ty: &SwiftType,
    members: &'members Members,
) -> Option<(&'members str, &'members SwiftType)> {
    let only = member_name(ty)?;
    members
        .iter()
        .find(|(member, expanded)| member == only && *expanded != SwiftType::named(VALUE, &[]))
        .map(|(member, expanded)| (member.as_str(), expanded))
}

/// What a forwarder crosses at the leaves of a type a requirement takes or gives.
pub(crate) trait Leaves {
    /// The member of the protocol a value of `ty` is that crosses, where it is one.
    fn leaf<'ty>(&self, ty: &'ty SwiftType) -> Option<&'ty str>;
    /// The type a member that holds a leaf inside another is, where `ty` is such a member.
    fn expanded(&self, ty: &SwiftType) -> Option<&SwiftType>;
    /// Whether `ty` holds a leaf anywhere in it.
    fn holds(&self, ty: &SwiftType) -> bool;
    /// `value`, of the member `member`, crossed `toward` a side.
    fn crossed_leaf(&self, value: Expression, member: &str, toward: Toward) -> Expression;
}

/// The leaves of a forwarder of a value of the program's held as a function: the value and the
/// members of `members` that are its type, given back made a function as `holder` was, or by
/// the maker where the requirement was handed none.
pub(crate) struct ProgramLeaves<'leaves> {
    pub(crate) members: &'leaves Members,
    pub(crate) holder: Option<&'leaves Expression>,
}

impl Leaves for ProgramLeaves<'_> {
    fn leaf<'ty>(&self, ty: &'ty SwiftType) -> Option<&'ty str> {
        self_member(ty, self.members)
    }

    fn expanded(&self, ty: &SwiftType) -> Option<&SwiftType> {
        expanded_member(ty, self.members).map(|(_, expanded)| expanded)
    }

    fn holds(&self, ty: &SwiftType) -> bool {
        names_value(ty, self.members)
    }

    fn crossed_leaf(&self, value: Expression, member: &str, toward: Toward) -> Expression {
        match toward {
            Toward::Impl => value
                .member("programValue")
                .call(vec![Expression::Metatype(impl_member(member))]),
            Toward::Generic => remade(value, self.holder),
        }
    }
}

/// Which side a value crosses to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Toward {
    /// The impl's, which holds the value's own type as it is.
    Impl,
    /// Generic code's, which holds it as the function made of it.
    Generic,
}

/// `ty` as the impl writes it: each member that is a leaf its own, `Impl.member`.
pub(crate) fn impl_type(ty: &SwiftType, leaves: &dyn Leaves) -> SwiftType {
    if let Some(member) = leaves.leaf(ty) {
        return impl_member(member);
    }
    let each = |parts: &[SwiftType]| parts.iter().map(|part| impl_type(part, leaves)).collect();
    match ty {
        SwiftType::Named { path, arguments } => SwiftType::Named {
            path: path.clone(),
            arguments: each(arguments),
        },
        SwiftType::Tuple(parts) => SwiftType::Tuple(each(parts)),
        SwiftType::Opaque(parts) => SwiftType::Opaque(each(parts)),
        SwiftType::Metatype(inner) => SwiftType::Metatype(Box::new(impl_type(inner, leaves))),
        SwiftType::Existential(inner) => SwiftType::Existential(Box::new(impl_type(inner, leaves))),
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params),
            throws: throws.clone(),
            output: Box::new(impl_type(output, leaves)),
        },
        SwiftType::Member {
            base,
            name,
            arguments,
        } => SwiftType::Member {
            base: Box::new(impl_type(base, leaves)),
            name: name.clone(),
            arguments: each(arguments),
        },
        SwiftType::Conforming => SwiftType::Conforming,
    }
}

/// What makes the function of `made`, a value of the type: the holder of a value the requirement
/// was handed, or the maker.
pub(super) fn remade(made: Expression, holder: Option<&Expression>) -> Expression {
    match holder {
        Some(holder) => holder.clone().member("remade").call(vec![made]),
        None => Expression::TypeName(SwiftType::named(MAKING, &[]))
            .member("made")
            .call(vec![made]),
    }
}

/// The function that crosses a value of `part`, as generic code writes it, `toward` a side.
pub(crate) fn crossing(
    part: &SwiftType,
    leaves: &dyn Leaves,
    toward: Toward,
) -> Option<Expression> {
    let name = "part".to_owned();
    let crossed_part = crossed(Expression::name(&name), part, leaves, toward)?
        .unwrap_or_else(|| Expression::name(&name));
    let (from, to) = match toward {
        Toward::Impl => (part.clone(), impl_type(part, leaves)),
        Toward::Generic => (impl_type(part, leaves), part.clone()),
    };
    Some(Expression::Closure {
        params: vec![(name, from)],
        throws: None,
        output: to,
        body: vec![Statement::Return(Some(crossed_part))],
    })
}

/// `value`, of `ty` as generic code writes it, crossed `toward` a side. `Some(None)` where `ty`
/// holds no leaf, and None where it holds one in a type nothing crosses.
pub(crate) fn crossed(
    value: Expression,
    ty: &SwiftType,
    leaves: &dyn Leaves,
    toward: Toward,
) -> Option<Option<Expression>> {
    if let Some(member) = leaves.leaf(ty) {
        return Some(Some(leaves.crossed_leaf(value, member, toward)));
    }
    // A member that holds a leaf inside another crosses as that type, which the forwarder says
    // the impl's member is.
    if let Some(expanded) = leaves.expanded(ty) {
        return Some(Some(
            crossed(value.clone(), expanded, leaves, toward)?.unwrap_or(value),
        ));
    }
    if !leaves.holds(ty) {
        return Some(None);
    }
    let each = |part: &SwiftType| crossing(part, leaves, toward);
    match ty {
        SwiftType::Named { path, arguments } => {
            let path: Vec<&str> = path.iter().map(String::as_str).collect();
            match (path.as_slice(), arguments.as_slice()) {
                (["Swift", "Optional"] | ["Swift", "Array"], [part]) => {
                    Some(Some(value.member("map").call(vec![each(part)?])))
                }
                (["Swift", "ArraySlice"], [part]) => Some(Some(
                    Expression::TypeName(SwiftType::named("Swift", &["ArraySlice"]))
                        .call(vec![value.member("map").call(vec![each(part)?])]),
                )),
                (["RydshiftMirror", "Vec"], [part]) => {
                    Some(Some(value.member("crossed").call(vec![each(part)?])))
                }
                (["RydshiftMirror", "Box"], [part]) => {
                    let held = crossed(value.clone().member("value"), part, leaves, toward)?
                        .unwrap_or_else(|| value.member("value"));
                    Some(Some(
                        Expression::TypeName(SwiftType::named("RydshiftMirror", &["Box"]))
                            .call(vec![held]),
                    ))
                }
                (["RydshiftMirror", "RustResult"], [payload, failure]) => {
                    let mut made = value;
                    if leaves.holds(payload) {
                        made = made.member("map").call(vec![each(payload)?]);
                    }
                    if leaves.holds(failure) {
                        made = made.member("mapErr").call(vec![each(failure)?]);
                    }
                    Some(Some(made))
                }
                _ => None,
            }
        }
        SwiftType::Tuple(parts) => {
            // A tuple is crossed part by part, read once.
            let whole = "whole".to_owned();
            let mut made = Vec::new();
            for (index, part) in parts.iter().enumerate() {
                let field = Expression::name(&whole).member(&index.to_string());
                made.push(crossed(field.clone(), part, leaves, toward)?.unwrap_or(field));
            }
            let (from, to) = match toward {
                Toward::Impl => (ty.clone(), impl_type(ty, leaves)),
                Toward::Generic => (impl_type(ty, leaves), ty.clone()),
            };
            Some(Some(
                Expression::Closure {
                    params: vec![(whole, from)],
                    throws: None,
                    output: to,
                    body: vec![Statement::Return(Some(Expression::Tuple(made)))],
                }
                .call(vec![value]),
            ))
        }
        SwiftType::Opaque(_)
        | SwiftType::Metatype(_)
        | SwiftType::Existential(_)
        | SwiftType::Function { .. }
        | SwiftType::Member { .. }
        | SwiftType::Conforming => None,
    }
}
