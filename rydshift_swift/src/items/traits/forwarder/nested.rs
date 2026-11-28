//! A value of a type that holds a type a forwarder crosses, taken or given by a requirement it
//! meets: each value of that type crossed as the forwarder's leaves say (`Leaves`), inside an
//! optional, a result, a vector, a box, an array or a tuple, and an object of a trait of the
//! crate's as the leaves cross it. A program value's forwarder reads
//! the value through what holds it toward the impl and makes the function of it toward generic
//! code (`ProgramLeaves`); a view's crosses the view and the members its bound names otherwise
//! (`viewed.rs`).

use super::MAKING;
use super::members::{impl_member, member_name, names_value, self_member};
use crate::drops::glues::VALUE;
use crate::runtime::thrown::panics;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};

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
        SwiftType::Any => SwiftType::Any,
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
    /// `value`, an object of `ty`, the existential of an object protocol of the crate's, crossed
    /// `toward` a side, where the forwarder crosses such an object.
    fn crossed_object(
        &self,
        value: Expression,
        ty: &SwiftType,
        toward: Toward,
    ) -> Option<Expression>;
    /// `value`, an item of the iterator a bound on the value is, `ty`, crossed `toward` a side,
    /// where the two sides hold its items otherwise.
    fn crossed_item(
        &self,
        _value: Expression,
        _ty: &SwiftType,
        _toward: Toward,
    ) -> Option<Expression> {
        None
    }
}

/// The bound on the value whose item `ty` is: `Bound2.Item`.
pub(crate) fn bound_item(ty: &SwiftType) -> Option<&str> {
    if let SwiftType::Named { path, arguments } = ty
        && arguments.is_empty()
        && let [bound, item] = path.as_slice()
        && item == "Item"
        && bound.starts_with("Bound")
    {
        return Some(bound);
    }
    if let SwiftType::Member {
        base,
        name,
        arguments,
    } = ty
        && name == "Item"
        && arguments.is_empty()
        && let SwiftType::Named { path, arguments } = base.as_ref()
        && arguments.is_empty()
        && let [bound] = path.as_slice()
        && bound.starts_with("Bound")
    {
        Some(bound)
    } else {
        None
    }
}

/// `value`, an item of the iterator `bound` is, crossed `toward` a side by what the code that
/// handed the view registered of its items each way (`crossedItems`).
pub(crate) fn crossed_bound_item(value: Expression, bound: &str, toward: Toward) -> Expression {
    let item = match toward {
        Toward::Impl => SwiftType::named(super::IMPL, &[bound, "Item"]),
        Toward::Generic => SwiftType::named(bound, &["Item"]),
    };
    Expression::TypeName(Runtime::Viewed(Viewed::CrossedViews).ty(Vec::new()))
        .member("converted")
        .call_with(vec![
            Argument { label: None, value },
            Argument {
                label: Some("as".to_owned()),
                value: Expression::Metatype(item),
            },
        ])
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

    // A program value's forwarder crosses no object that names the value.
    fn crossed_object(
        &self,
        _value: Expression,
        _ty: &SwiftType,
        _toward: Toward,
    ) -> Option<Expression> {
        None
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

impl Toward {
    /// The other side: what a function takes crosses the other way to what it gives.
    pub(crate) fn back(self) -> Toward {
        match self {
            Toward::Impl => Toward::Generic,
            Toward::Generic => Toward::Impl,
        }
    }
}

/// The sides a value of `ty`, as generic code writes it, crosses from and to, toward `toward`.
fn sides_of(ty: &SwiftType, leaves: &dyn Leaves, toward: Toward) -> (SwiftType, SwiftType) {
    match toward {
        Toward::Impl => (ty.clone(), impl_type(ty, leaves)),
        Toward::Generic => (impl_type(ty, leaves), ty.clone()),
    }
}

/// The function that calls `function`, of `params` and `output` as generic code writes them,
/// toward `toward`: what it is handed crossed back first, and what it gives crossed.
fn crossed_function(
    function: Expression,
    (params, output, throws): (&[SwiftType], &SwiftType, bool),
    leaves: &dyn Leaves,
    toward: Toward,
) -> Option<Expression> {
    let mut taken = Vec::new();
    let mut handed = Vec::new();
    for (index, param) in params.iter().enumerate() {
        let name = format!("argument{index}");
        let (_, to) = sides_of(param, leaves, toward);
        let argument = crossed(Expression::name(&name), param, leaves, toward.back())?
            .unwrap_or_else(|| Expression::name(&name));
        taken.push((name, to));
        handed.push(argument);
    }
    let called = function.call(handed);
    let called = if throws { called.tried() } else { called };
    let given = crossed(called.clone(), output, leaves, toward)?.unwrap_or(called);
    Some(Expression::Closure {
        params: taken,
        throws: throws.then(panics),
        output: sides_of(output, leaves, toward).1,
        body: vec![Statement::Return(Some(given))],
    })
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
        SwiftType::Any => SwiftType::Any,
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
    let (from, to) = sides_of(part, leaves, toward);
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
    if let Some(item) = leaves.crossed_item(value.clone(), ty, toward) {
        return Some(Some(item));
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
                // A function pointer is the same pointer of its function crossed.
                (["RydshiftMirror", "FnPointer"], [function]) => {
                    Some(Some(value.member("adapted").call(vec![each(function)?])))
                }
                (["RydshiftMirror", "Box"], [part]) => {
                    let held = crossed(value.clone().member("value"), part, leaves, toward)?
                        .unwrap_or_else(|| value.member("value"));
                    Some(Some(
                        Expression::TypeName(SwiftType::named("RydshiftMirror", &["Box"]))
                            .call(vec![held]),
                    ))
                }
                // A view of an iterator crosses its items each way.
                (["RydshiftMirror", "Iter"], [part]) => {
                    Some(Some(value.member("crossedItems").call(vec![
                        each(part)?,
                        crossing(part, leaves, toward.back())?,
                    ])))
                }
                // A function object calls the original with what it is handed crossed back, and
                // crosses what it gives; it drops, clones and copies as the original does.
                (["RydshiftMirror", "Owning"], [params @ .., output]) => {
                    let (from, _) = sides_of(ty, leaves, toward);
                    let adapted = "adapted".to_owned();
                    let function = crossed_function(
                        Expression::name(&adapted).member("call"),
                        (params, output, true),
                        leaves,
                        toward,
                    )?;
                    let (_, function_type) = sides_of(
                        &SwiftType::Function {
                            params: params.to_vec(),
                            throws: Some(Box::new(panics().ty)),
                            output: Box::new(output.clone()),
                        },
                        leaves,
                        toward,
                    );
                    Some(Some(value.member("adapted").call(vec![
                        Expression::Closure {
                            params: vec![(adapted, from)],
                            throws: None,
                            output: function_type,
                            body: vec![Statement::Return(Some(function))],
                        },
                    ])))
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
            let (from, to) = sides_of(ty, leaves, toward);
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
        // A function value is read once, and called through a function of the other side's.
        SwiftType::Function {
            params,
            throws,
            output,
        } => {
            let whole = "whole".to_owned();
            let (from, to) = sides_of(ty, leaves, toward);
            let function = crossed_function(
                Expression::name(&whole),
                (params, output, throws.is_some()),
                leaves,
                toward,
            )?;
            Some(Some(
                Expression::Closure {
                    params: vec![(whole, from)],
                    throws: None,
                    output: to,
                    body: vec![Statement::Return(Some(function))],
                }
                .call(vec![value]),
            ))
        }
        // An object of a trait of the crate's crosses as the module's crossed conformer of it.
        SwiftType::Existential(_) => leaves.crossed_object(value, ty, toward).map(Some),
        SwiftType::Opaque(_)
        | SwiftType::Metatype(_)
        | SwiftType::Member { .. }
        | SwiftType::Conforming
        | SwiftType::Any => None,
    }
}
