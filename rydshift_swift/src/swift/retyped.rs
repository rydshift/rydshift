//! Every type a declaration writes, its members' and its bodies' too, each replaced.

use super::{
    Argument, Case, Declaration, Expression, Function, Generic, Param, Requirement, Statement,
    Throws, Type,
};

/// What each type is replaced with.
type Retype<'retype> = &'retype dyn Fn(&Type) -> Type;

/// Replaces each type `declaration` writes with what `retype` makes of it.
pub(crate) fn retype_declaration(declaration: &mut Declaration, retype: Retype<'_>) {
    match declaration {
        Declaration::Function(function)
        | Declaration::Disfavored(function)
        | Declaration::Entry(function)
        | Declaration::Override(function)
        | Declaration::Private(function) => retype_function(function, retype),
        Declaration::MainActor(inner) => retype_declaration(inner, retype),
        Declaration::Namespace { members, .. } => retype_members(members, retype),
        Declaration::Extension {
            requirements,
            members,
            ..
        } => {
            retype_requirements(requirements, retype);
            retype_members(members, retype);
        }
        Declaration::Conformance {
            protocol,
            requirements,
            members,
            ..
        } => {
            *protocol = retype(protocol);
            retype_requirements(requirements, retype);
            retype_members(members, retype);
        }
        Declaration::Struct {
            conforms,
            requirements,
            members,
            ..
        }
        | Declaration::Protocol {
            conforms,
            requirements,
            members,
            ..
        } => {
            retype_types(conforms, retype);
            retype_requirements(requirements, retype);
            retype_members(members, retype);
        }
        Declaration::GenericStruct {
            generics,
            conforms,
            requirements,
            members,
            ..
        }
        | Declaration::Witness {
            generics,
            conforms,
            requirements,
            members,
            ..
        } => {
            retype_generics(generics, retype);
            retype_types(conforms, retype);
            retype_requirements(requirements, retype);
            retype_members(members, retype);
        }
        Declaration::Enum {
            requirements,
            cases,
            members,
            ..
        } => {
            retype_requirements(requirements, retype);
            for Case { fields, .. } in cases {
                for (_, ty) in fields {
                    *ty = retype(ty);
                }
            }
            retype_members(members, retype);
        }
        Declaration::Stored { ty, .. } | Declaration::TypeAlias { ty, .. } => *ty = retype(ty),
        Declaration::Computed { ty, get, set, .. }
        | Declaration::StaticComputed { ty, get, set, .. } => {
            *ty = retype(ty);
            retype_statements(get, retype);
            if let Some(set) = set {
                retype_statements(set, retype);
            }
        }
        Declaration::Initializer { params, body }
        | Declaration::OverridingInitializer { params, body } => {
            retype_params(params, retype);
            retype_statements(body, retype);
        }
        Declaration::Static { ty, value, .. } => {
            *ty = retype(ty);
            retype_expression(value, retype);
        }
        Declaration::AssociatedType {
            conforms,
            default,
            requirements,
            ..
        } => {
            for ty in conforms.iter_mut().chain(default) {
                *ty = retype(ty);
            }
            retype_requirements(requirements, retype);
        }
        Declaration::Class {
            superclass,
            conforms,
            members,
            ..
        } => {
            *superclass = retype(superclass);
            retype_types(conforms, retype);
            retype_members(members, retype);
        }
        Declaration::FinalClass {
            generics,
            superclass,
            requirements,
            members,
            ..
        } => {
            retype_generics(generics, retype);
            *superclass = retype(superclass);
            retype_requirements(requirements, retype);
            retype_members(members, retype);
        }
        Declaration::Deinit(body) => retype_statements(body, retype),
    }
}

fn retype_members(members: &mut [Declaration], retype: Retype<'_>) {
    for member in members {
        retype_declaration(member, retype);
    }
}

fn retype_types(types: &mut [Type], retype: Retype<'_>) {
    for ty in types {
        *ty = retype(ty);
    }
}

fn retype_generics(generics: &mut [Generic], retype: Retype<'_>) {
    for Generic { conforms, .. } in generics {
        if let Some(conforms) = conforms {
            *conforms = retype(conforms);
        }
    }
}

fn retype_requirements(requirements: &mut [Requirement], retype: Retype<'_>) {
    for Requirement { left, right, .. } in requirements {
        *left = retype(left);
        *right = retype(right);
    }
}

fn retype_params(params: &mut [Param], retype: Retype<'_>) {
    for Param { ty, .. } in params {
        *ty = retype(ty);
    }
}

fn retype_throws(throws: &mut Option<Throws>, retype: Retype<'_>) {
    if let Some(Throws { ty, .. }) = throws {
        *ty = retype(ty);
    }
}

pub(crate) fn retype_function(function: &mut Function, retype: Retype<'_>) {
    retype_generics(&mut function.generics, retype);
    retype_params(&mut function.params, retype);
    retype_throws(&mut function.throws, retype);
    function.output = retype(&function.output);
    retype_requirements(&mut function.requirements, retype);
    if let Some(body) = &mut function.body {
        retype_statements(body, retype);
    }
}

fn retype_statements(statements: &mut [Statement], retype: Retype<'_>) {
    for statement in statements {
        retype_statement(statement, retype);
    }
}

fn retype_statement(statement: &mut Statement, retype: Retype<'_>) {
    match statement {
        Statement::Let { ty, value, .. } | Statement::Var { ty, value, .. } => {
            if let Some(ty) = ty {
                *ty = retype(ty);
            }
            if let Some(value) = value {
                retype_expression(value, retype);
            }
        }
        Statement::Expression(value) | Statement::Throw(value) => retype_expression(value, retype),
        Statement::Return(value) => {
            if let Some(value) = value {
                retype_expression(value, retype);
            }
        }
        Statement::Assign { target, value } => {
            retype_expression(target, retype);
            retype_expression(value, retype);
        }
        Statement::If {
            condition,
            then,
            otherwise,
        } => {
            retype_expression(condition, retype);
            retype_statements(then, retype);
            if let Some(otherwise) = otherwise {
                retype_statements(otherwise, retype);
            }
        }
        Statement::Switch {
            value,
            cases,
            default,
        } => {
            retype_expression(value, retype);
            for (_, case) in cases {
                retype_statements(case, retype);
            }
            retype_statements(default, retype);
        }
        Statement::ForIn {
            ty,
            sequence: value,
            body,
            ..
        }
        | Statement::WhileLet {
            ty, value, body, ..
        } => {
            *ty = retype(ty);
            retype_expression(value, retype);
            retype_statements(body, retype);
        }
        Statement::IfCase { value, then, .. } => {
            retype_expression(value, retype);
            retype_statements(then, retype);
        }
        Statement::IfAvailable {
            then, otherwise, ..
        } => {
            retype_statements(then, retype);
            retype_statements(otherwise, retype);
        }
        Statement::Loop { body, .. } | Statement::Defer(body) => retype_statements(body, retype),
        Statement::Do { body, catch, .. } => {
            retype_statements(body, retype);
            if let Some(catch) = catch {
                catch.thrown = retype(&catch.thrown);
                retype_statements(&mut catch.body, retype);
            }
        }
        Statement::Local(function) => retype_function(function, retype),
        Statement::Break(_) | Statement::Continue(_) | Statement::Suspend { .. } => {}
    }
}

fn retype_arguments(arguments: &mut [Argument], retype: Retype<'_>) {
    for Argument { value, .. } in arguments {
        retype_expression(value, retype);
    }
}

fn retype_expression(expression: &mut Expression, retype: Retype<'_>) {
    match expression {
        Expression::TypeName(ty) | Expression::Metatype(ty) | Expression::Typed { ty, .. } => {
            *ty = retype(ty);
        }
        Expression::Cast { value, ty, .. } | Expression::FunctionValue { value, ty } => {
            retype_expression(value, retype);
            *ty = retype(ty);
        }
        Expression::Closure {
            params,
            throws,
            output,
            body,
        } => {
            for (_, ty) in params {
                *ty = retype(ty);
            }
            retype_throws(throws, retype);
            *output = retype(output);
            retype_statements(body, retype);
        }
        Expression::Asynchronous {
            throws,
            output,
            body,
        } => {
            retype_throws(throws, retype);
            *output = retype(output);
            retype_statements(body, retype);
        }
        Expression::Try { value, .. }
        | Expression::Member(value, _)
        | Expression::Await(value)
        | Expression::Forced(value)
        | Expression::InOut(value)
        | Expression::Whole(value)
        | Expression::Contextual(value)
        | Expression::Prefix { operand: value, .. } => retype_expression(value, retype),
        Expression::Call {
            callee: base,
            arguments,
        }
        | Expression::Indexed { base, arguments } => {
            retype_expression(base, retype);
            retype_arguments(arguments, retype);
        }
        Expression::Binary { lhs, rhs, .. }
        | Expression::Subscript {
            base: lhs,
            index: rhs,
        } => {
            retype_expression(lhs, retype);
            retype_expression(rhs, retype);
        }
        Expression::Tuple(parts) | Expression::Array(parts) => {
            for part in parts {
                retype_expression(part, retype);
            }
        }
        Expression::Name(_)
        | Expression::Literal(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit => {}
    }
}
