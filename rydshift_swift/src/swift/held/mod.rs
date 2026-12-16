//! A closure that throws, written straight to a place, held in a constant first: Swift's compiler
//! crashes on one written to a property of a generic type, as `MutRef`'s `value` is, where it
//! captures a value of a class generic over a type pack, as the runtime's `Owning` is. So is a
//! closure handed straight to a call: one the compiler writes at the form of the parameter it is
//! handed to, an element of a type pack as `Owning.call`'s or a type parameter as a generic
//! type's initializer's, crashes its IR generation or its inliner where it throws a type.
//!
//! A closure held in a constant may escape, so one that names a parameter that may not, a
//! nonescaping function, an `inout` or `self`, is left where it is. So is one that takes a tuple,
//! or a type its function's `where` clause makes one, or gives a function that does, whose
//! constant the compiler crashes on as it writes the thunk to a pack's elements, and one whose parameter says where it runs (`Expression::Contextual`).

use std::collections::BTreeSet;

use super::bodies::{expression_bodies, rewrite_bodies};
use super::{Declaration, Expression, File, Param, Statement, Type};
use tuples::{takes_tuple, tupled};

mod tuples;

/// `file` with each closure that throws, assigned to a place, and each handed straight to a
/// call, held in a constant first.
pub fn holding_closures(mut file: File) -> File {
    for declaration in &mut file.declarations {
        declaration_held(declaration);
    }
    file
}

fn declaration_held(declaration: &mut Declaration) {
    match declaration {
        Declaration::Function(function)
        | Declaration::Disfavored(function)
        | Declaration::Entry(function)
        | Declaration::Override(function)
        | Declaration::Private(function) => {
            if let Some(body) = function.body.take() {
                let scope = Scope {
                    pinned: pinned(&function.params),
                    tupled: tupled(&function.requirements),
                };
                function.body = Some(held(body, &scope));
            }
        }
        Declaration::Initializer { params, body }
        | Declaration::OverridingInitializer { params, body } => {
            *body = held(std::mem::take(body), &Scope::of(pinned(params)));
        }
        Declaration::MainActor(inner) => declaration_held(inner),
        Declaration::Namespace { members, .. }
        | Declaration::Extension { members, .. }
        | Declaration::Conformance { members, .. }
        | Declaration::Struct { members, .. }
        | Declaration::GenericStruct { members, .. }
        | Declaration::Enum { members, .. }
        | Declaration::Protocol { members, .. }
        | Declaration::Class { members, .. }
        | Declaration::FinalClass { members, .. }
        | Declaration::Witness { members, .. } => {
            for member in members {
                declaration_held(member);
            }
        }
        Declaration::Computed { get, set, .. } => {
            *get = held(std::mem::take(get), &Scope::default());
            if let Some(set) = set {
                *set = held(std::mem::take(set), &Scope::default());
            }
        }
        Declaration::StaticComputed { get, .. } => {
            *get = held(std::mem::take(get), &Scope::default());
        }
        Declaration::Deinit(body) => *body = held(std::mem::take(body), &Scope::default()),
        Declaration::Static { value, .. } => {
            expression_bodies(value, &mut |inner| held(inner, &Scope::default()));
        }
        Declaration::Stored { .. }
        | Declaration::AssociatedType { .. }
        | Declaration::TypeAlias { .. } => {}
    }
}

/// What a closure of a function's body is held by: the names it may not capture if it escapes,
/// and the types its `where` clause makes tuples, which a closure that takes one is left by.
#[derive(Clone, Default)]
struct Scope {
    pinned: BTreeSet<String>,
    tupled: Vec<Type>,
}

impl Scope {
    fn of(pinned: BTreeSet<String>) -> Self {
        Self {
            pinned,
            tupled: Vec::new(),
        }
    }
}

/// The names of `params` a closure that escapes may not capture: each `inout`, and each function
/// that may not escape.
fn pinned(params: &[Param]) -> BTreeSet<String> {
    params
        .iter()
        .filter(|param| {
            param.inout || (!param.escaping && matches!(param.ty, Type::Function { .. }))
        })
        .map(|param| param.name.clone())
        .collect()
}

fn held(mut body: Vec<Statement>, scope: &Scope) -> Vec<Statement> {
    // A local function's parameters are pinned in what it holds as its own are.
    let mut scope = scope.clone();
    for statement in &body {
        if let Statement::Local(function) = statement {
            scope.pinned.extend(pinned(&function.params));
        }
    }
    rewrite_bodies(&mut body, &mut |inner| held(inner, &scope));
    let mut count = 0_usize;
    held_in(body, &mut count, &scope)
}

/// `statements`, and those of each block of them, each assignment of a closure that throws split
/// into the constant that holds it and the assignment of that constant.
fn held_in(statements: Vec<Statement>, count: &mut usize, scope: &Scope) -> Vec<Statement> {
    let mut rewritten = Vec::with_capacity(statements.len());
    for statement in statements {
        let mut statement = called_closures_held(statement, &mut rewritten, count, scope);
        statement = match statement {
            Statement::Assign {
                target,
                value:
                    value @ Expression::Closure {
                        throws: Some(_), ..
                    },
            } => {
                let name = format!("assigned_closure_{count}");
                *count = count.saturating_add(1);
                rewritten.push(Statement::Let {
                    name: name.clone(),
                    ty: None,
                    value: Some(value),
                });
                rewritten.push(Statement::Assign {
                    target,
                    value: Expression::Name(name),
                });
                continue;
            }
            other => other,
        };
        match &mut statement {
            Statement::If {
                then, otherwise, ..
            } => {
                *then = held_in(std::mem::take(then), count, scope);
                if let Some(otherwise) = otherwise {
                    *otherwise = held_in(std::mem::take(otherwise), count, scope);
                }
            }
            Statement::Switch { cases, default, .. } => {
                for (_, case) in cases.iter_mut() {
                    *case = held_in(std::mem::take(case), count, scope);
                }
                *default = held_in(std::mem::take(default), count, scope);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                *then = held_in(std::mem::take(then), count, scope);
                *otherwise = held_in(std::mem::take(otherwise), count, scope);
            }
            Statement::ForIn { body, .. }
            | Statement::WhileLet { body, .. }
            | Statement::IfCase { then: body, .. }
            | Statement::Loop { body, .. }
            | Statement::Defer(body) => *body = held_in(std::mem::take(body), count, scope),
            Statement::Do { body, catch, .. } => {
                *body = held_in(std::mem::take(body), count, scope);
                if let Some(catch) = catch {
                    catch.body = held_in(std::mem::take(&mut catch.body), count, scope);
                }
            }
            Statement::Let { .. }
            | Statement::Var { .. }
            | Statement::Expression(_)
            | Statement::Throw(_)
            | Statement::Return(_)
            | Statement::Assign { .. }
            | Statement::Local(_)
            | Statement::Break(_)
            | Statement::Continue(_)
            | Statement::Suspend { .. } => {}
        }
        rewritten.push(statement);
    }
    rewritten
}

/// `statement` with each closure it hands straight to a call, outside the closures it holds,
/// held in a constant pushed to `rewritten` before it. Making a closure runs nothing, so making
/// it before the call's other arguments are read changes nothing.
fn called_closures_held(
    mut statement: Statement,
    rewritten: &mut Vec<Statement>,
    count: &mut usize,
    scope: &Scope,
) -> Statement {
    match &mut statement {
        Statement::Let {
            value: Some(value), ..
        }
        | Statement::Var {
            value: Some(value), ..
        }
        | Statement::Expression(value)
        | Statement::Throw(value)
        | Statement::Return(Some(value))
        | Statement::If {
            condition: value, ..
        }
        | Statement::Switch { value, .. }
        | Statement::ForIn {
            sequence: value, ..
        } => called_in(value, rewritten, count, scope),
        Statement::Assign { target, value } => {
            called_in(target, rewritten, count, scope);
            called_in(value, rewritten, count, scope);
        }
        Statement::Let { value: None, .. }
        | Statement::Var { value: None, .. }
        | Statement::Return(None)
        | Statement::WhileLet { .. }
        | Statement::IfCase { .. }
        | Statement::IfAvailable { .. }
        | Statement::Loop { .. }
        | Statement::Defer(_)
        | Statement::Do { .. }
        | Statement::Local(_)
        | Statement::Break(_)
        | Statement::Continue(_)
        | Statement::Suspend { .. } => {}
    }
    statement
}

fn called_in(
    expression: &mut Expression,
    rewritten: &mut Vec<Statement>,
    count: &mut usize,
    scope: &Scope,
) {
    match expression {
        // A closure's body is code of its own, which `held` rewrites.
        Expression::Closure { .. } | Expression::Asynchronous { .. } => {}
        Expression::Call { callee, arguments } => {
            called_in(callee, rewritten, count, scope);
            for argument in arguments {
                // Each is held at its own type: a function named as a value keeps it, and Swift
                // infers a constant of a closure written without one nonescaping where it is only
                // handed on.
                let held = if let Expression::Closure {
                    params,
                    throws,
                    output,
                    ..
                } = &argument.value
                    && (throws.is_some()
                        || type_has_typed_throws(output)
                        || params
                            .iter()
                            .any(|(_, param_ty)| type_has_typed_throws(param_ty)))
                    && !names_any(&argument.value, &scope.pinned)
                    && !takes_tuple(params, output, &scope.tupled)
                {
                    Some(Type::Function {
                        params: params.iter().map(|(_, ty)| ty.clone()).collect(),
                        throws: throws.as_ref().map(|thrown| Box::new(thrown.ty.clone())),
                        output: Box::new(output.clone()),
                    })
                } else if let Expression::FunctionValue { ty, .. } = &argument.value {
                    Some(ty.clone())
                } else {
                    None
                };
                if let Some(ty) = held {
                    let name = format!("called_closure_{count}");
                    *count = count.saturating_add(1);
                    let closure =
                        std::mem::replace(&mut argument.value, Expression::Name(name.clone()));
                    rewritten.push(Statement::Let {
                        name,
                        ty: Some(ty),
                        value: Some(closure),
                    });
                } else {
                    called_in(&mut argument.value, rewritten, count, scope);
                }
            }
        }
        Expression::Indexed { base, arguments } => {
            called_in(base, rewritten, count, scope);
            for argument in arguments {
                called_in(&mut argument.value, rewritten, count, scope);
            }
        }
        Expression::Try { value: base, .. }
        | Expression::Member(base, _)
        | Expression::Await(base)
        | Expression::Forced(base)
        | Expression::InOut(base)
        | Expression::Whole(base)
        | Expression::Contextual(base)
        | Expression::Cast { value: base, .. }
        | Expression::FunctionValue { value: base, .. }
        | Expression::Prefix { operand: base, .. } => called_in(base, rewritten, count, scope),
        Expression::Binary { lhs, rhs, .. }
        | Expression::Subscript {
            base: lhs,
            index: rhs,
        } => {
            called_in(lhs, rewritten, count, scope);
            called_in(rhs, rewritten, count, scope);
        }
        Expression::Tuple(parts) | Expression::Array(parts) => {
            for part in parts {
                called_in(part, rewritten, count, scope);
            }
        }
        Expression::Name(_)
        | Expression::Literal(_)
        | Expression::TypeName(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit
        | Expression::Metatype(_)
        | Expression::Typed { .. } => {}
    }
}

/// Whether `expression`, or code it holds, names one of `pinned` or `self`.
fn names_any(expression: &Expression, pinned: &BTreeSet<String>) -> bool {
    let names = |part: &Expression| names_any(part, pinned);
    match expression {
        Expression::Name(name) => pinned.contains(name),
        Expression::SelfValue | Expression::SuperInit => true,
        Expression::Closure { body, .. } | Expression::Asynchronous { body, .. } => body
            .iter()
            .any(|statement| statement_names_any(statement, pinned)),
        Expression::Try { value: base, .. }
        | Expression::Member(base, _)
        | Expression::Await(base)
        | Expression::Forced(base)
        | Expression::InOut(base)
        | Expression::Whole(base)
        | Expression::Contextual(base)
        | Expression::Cast { value: base, .. }
        | Expression::FunctionValue { value: base, .. }
        | Expression::Prefix { operand: base, .. } => names(base),
        Expression::Call { callee, arguments }
        | Expression::Indexed {
            base: callee,
            arguments,
        } => names(callee) || arguments.iter().any(|argument| names(&argument.value)),
        Expression::Binary { lhs, rhs, .. }
        | Expression::Subscript {
            base: lhs,
            index: rhs,
        } => names(lhs) || names(rhs),
        Expression::Tuple(parts) | Expression::Array(parts) => parts.iter().any(names),
        Expression::Literal(_)
        | Expression::TypeName(_)
        | Expression::Implicit(_)
        | Expression::Metatype(_)
        | Expression::Typed { .. } => false,
    }
}

fn statement_names_any(statement: &Statement, pinned: &BTreeSet<String>) -> bool {
    let names = |part: &Expression| names_any(part, pinned);
    let block = |statements: &[Statement]| {
        statements
            .iter()
            .any(|statement| statement_names_any(statement, pinned))
    };
    match statement {
        Statement::Let { value, .. } | Statement::Var { value, .. } | Statement::Return(value) => {
            value.as_ref().is_some_and(names)
        }
        Statement::Expression(value) | Statement::Throw(value) => names(value),
        Statement::Assign { target, value } => names(target) || names(value),
        Statement::If {
            condition,
            then,
            otherwise,
        } => names(condition) || block(then) || otherwise.as_deref().is_some_and(block),
        Statement::Switch {
            value,
            cases,
            default,
        } => names(value) || cases.iter().any(|(_, case)| block(case)) || block(default),
        Statement::ForIn {
            sequence: value,
            body,
            ..
        }
        | Statement::WhileLet { value, body, .. }
        | Statement::IfCase {
            value, then: body, ..
        } => names(value) || block(body),
        Statement::IfAvailable {
            then, otherwise, ..
        } => block(then) || block(otherwise),
        Statement::Loop { body, .. } | Statement::Defer(body) => block(body),
        Statement::Do { body, catch, .. } => {
            block(body) || catch.as_ref().is_some_and(|catch| block(&catch.body))
        }
        Statement::Local(function) => function.body.as_deref().is_some_and(block),
        Statement::Break(_) | Statement::Continue(_) | Statement::Suspend { .. } => false,
    }
}

/// Whether `ty` mentions a typed-throwing function type anywhere inside it.
fn type_has_typed_throws(ty: &Type) -> bool {
    match ty {
        Type::Function {
            params,
            throws,
            output,
        } => {
            throws.is_some()
                || type_has_typed_throws(output)
                || params.iter().any(type_has_typed_throws)
        }
        Type::Named { arguments, .. } => arguments.iter().any(type_has_typed_throws),
        Type::Tuple(elements) | Type::Opaque(elements) => {
            elements.iter().any(type_has_typed_throws)
        }
        Type::Metatype(inner) | Type::Existential(inner) => type_has_typed_throws(inner),
        Type::Member {
            base, arguments, ..
        } => type_has_typed_throws(base) || arguments.iter().any(type_has_typed_throws),
        Type::Conforming | Type::Any => false,
    }
}

#[cfg(test)]
mod tests;
