//! A walk over every expression of a module's code, to change each in place: what a back end
//! lowers before it generates. A const argument a call hands that generic code computes is code
//! too, as is the body the module keeps of it, and both are walked.

pub use crate::walk_ref::{
    visit_expression, visit_expression_shallow, visit_function, visit_item, visit_module,
};

use crate::Module;
use crate::body::{Block, Statement};
use crate::call::ConstArgument;
use crate::expression::{Expression, ExpressionKind, MatchArm};
use crate::item::{Code, Function, Item};
use crate::pattern::Pattern;

/// Hands `visit` every expression of `module`'s items, each after the expressions in it.
pub fn module_expressions(module: &mut Module, visit: &mut dyn FnMut(&mut Expression)) {
    for item in &mut module.items {
        item_expressions(item, visit);
    }
    for computed in &mut module.computed {
        expression(&mut computed.body.value, visit);
    }
}

/// Hands `visit` every expression of `item`'s code, each after the expressions in it.
pub fn item_expressions(item: &mut Item, visit: &mut dyn FnMut(&mut Expression)) {
    match item {
        Item::Constant(constant) => expression(&mut constant.body.value, visit),
        Item::Function(function) => function_expressions(function, visit),
        Item::Trait(trait_item) => {
            for method in &mut trait_item.methods {
                if let Some(function) = &mut method.default {
                    function_expressions(function, visit);
                }
            }
        }
        Item::Impl(implementation) => {
            for function in &mut implementation.functions {
                function_expressions(function, visit);
            }
            for constant in &mut implementation.associated_constants {
                expression(&mut constant.body.value, visit);
            }
        }
        Item::Adt(_) | Item::TypeAlias(_) => {}
    }
}

/// Hands `visit` every expression of `function`'s code, each after the expressions in it.
pub fn function_expressions(function: &mut Function, visit: &mut dyn FnMut(&mut Expression)) {
    match &mut function.code {
        Code::Body { params, body } => {
            params_expressions(params, visit);
            expression(&mut body.value, visit);
        }
        Code::Declared { params, .. } => params_expressions(params, visit),
        Code::Island(island) => {
            if let Some(proxied) = &mut island.proxied {
                expression(&mut proxied.body.value, visit);
                for method in &mut proxied.methods {
                    expression(&mut method.call, visit);
                }
            }
        }
    }
}

fn params_expressions(params: &mut [crate::item::Param], visit: &mut dyn FnMut(&mut Expression)) {
    for param in params {
        if let Some(pattern) = &mut param.pattern {
            pattern_expressions(pattern, visit);
        }
    }
}

/// Hands `visit` every expression of `value`, each after the expressions in it, `value` last.
pub fn expression_tree(value: &mut Expression, visit: &mut dyn FnMut(&mut Expression)) {
    expression(value, visit);
}

fn block(block: &mut Block, visit: &mut dyn FnMut(&mut Expression)) {
    for statement in &mut block.statements {
        match statement {
            Statement::Expression(value) => expression(value, visit),
            Statement::Let {
                pattern,
                initializer,
                otherwise,
            } => {
                pattern_expressions(pattern, visit);
                if let Some(initializer) = initializer {
                    expression(initializer, visit);
                }
                if let Some(otherwise) = otherwise {
                    self::block(otherwise, visit);
                }
            }
        }
    }
    if let Some(tail) = &mut block.tail {
        expression(tail, visit);
    }
}

/// The calls a pattern makes: a deref pattern's `Deref::deref`.
fn pattern_expressions(pattern: &mut Pattern, visit: &mut dyn FnMut(&mut Expression)) {
    match pattern {
        Pattern::DerefCall { call, pattern, .. } => {
            expression(call, visit);
            pattern_expressions(pattern, visit);
        }
        Pattern::Wildcard
        | Pattern::Never
        | Pattern::Binding { .. }
        | Pattern::Literal { .. }
        | Pattern::Range { .. } => {}
        Pattern::BindingAt { pattern, .. } | Pattern::Deref { pattern, .. } => {
            pattern_expressions(pattern, visit);
        }
        Pattern::Or { alternatives, .. } => {
            for alternative in alternatives {
                pattern_expressions(alternative, visit);
            }
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            for (_, field) in fields {
                pattern_expressions(field, visit);
            }
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => {
            for part in prefix.iter_mut().chain(suffix.iter_mut()) {
                pattern_expressions(part, visit);
            }
            if let Some(rest) = rest {
                pattern_expressions(&mut rest.pattern, visit);
            }
        }
    }
}

fn expressions(values: &mut [Expression], visit: &mut dyn FnMut(&mut Expression)) {
    for value in values {
        expression(value, visit);
    }
}

fn expression(value: &mut Expression, visit: &mut dyn FnMut(&mut Expression)) {
    match &mut value.kind {
        ExpressionKind::Literal(_)
        | ExpressionKind::Local(_)
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Item(_)
        | ExpressionKind::Static(_)
        | ExpressionKind::StaticMut(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::Continue { .. } => {}
        ExpressionKind::Computed { constants, .. } => {
            for given in constants {
                if let ConstArgument::Built {
                    expression: built, ..
                } = &mut given.argument
                {
                    expression(built, visit);
                }
            }
        }
        ExpressionKind::Unary { operand, .. }
        | ExpressionKind::Cast(operand)
        | ExpressionKind::Deref(operand)
        | ExpressionKind::Coerce { operand, .. }
        | ExpressionKind::Copy { operand, .. }
        | ExpressionKind::Try { operand, .. } => expression(operand, visit),
        ExpressionKind::Binary { lhs, rhs, .. }
        | ExpressionKind::Logical { lhs, rhs, .. }
        | ExpressionKind::Assign {
            target: lhs,
            value: rhs,
        }
        | ExpressionKind::AssignOp {
            target: lhs,
            value: rhs,
            ..
        }
        | ExpressionKind::Range {
            start: lhs,
            end: rhs,
        } => {
            expression(lhs, visit);
            expression(rhs, visit);
        }
        ExpressionKind::Let { scrutinee, pattern } => {
            expression(scrutinee, visit);
            pattern_expressions(pattern, visit);
        }
        ExpressionKind::Call { call, arguments } => {
            for constant in &mut call.const_arguments {
                if let ConstArgument::Built {
                    expression: built, ..
                } = constant
                {
                    expression(built, visit);
                }
            }
            // What a provided method's call hands an impl's own of it is code of the call too.
            if let Some(provided) = &mut call.provided {
                expressions(&mut provided.operands, visit);
            }
            expressions(arguments, visit);
        }
        ExpressionKind::CallValue {
            callee, arguments, ..
        } => {
            expression(callee, visit);
            expressions(arguments, visit);
        }
        ExpressionKind::Closure {
            params,
            body,
            captures,
            lent,
            ..
        } => {
            for capture in captures.iter_mut().chain(lent.iter_mut()) {
                expression(&mut capture.value, visit);
            }
            for param in params {
                if let Some(pattern) = &mut param.pattern {
                    pattern_expressions(pattern, visit);
                }
            }
            expression(body, visit);
        }
        ExpressionKind::Yield(inner)
        | ExpressionKind::Scope { value: inner, .. }
        | ExpressionKind::Temporary { value: inner, .. }
        | ExpressionKind::Loop { body: inner, .. }
        | ExpressionKind::Labelled { body: inner, .. }
        | ExpressionKind::Borrow { place: inner, .. }
        | ExpressionKind::Repeat { value: inner, .. }
        | ExpressionKind::TupleField { base: inner, .. }
        | ExpressionKind::Field { base: inner, .. }
        | ExpressionKind::StdField { base: inner, .. }
        | ExpressionKind::FormatArguments {
            arguments: inner, ..
        }
        | ExpressionKind::IntegerCrossing { value: inner, .. } => expression(inner, visit),
        ExpressionKind::If {
            condition,
            then,
            otherwise,
            ..
        } => {
            expression(condition, visit);
            expression(then, visit);
            if let Some(otherwise) = otherwise {
                expression(otherwise, visit);
            }
        }
        ExpressionKind::Match { scrutinee, arms } => {
            expression(scrutinee, visit);
            for MatchArm {
                pattern,
                guard,
                body,
            } in arms
            {
                pattern_expressions(pattern, visit);
                if let Some(guard) = guard {
                    expression(guard, visit);
                }
                expression(body, visit);
            }
        }
        ExpressionKind::For {
            item,
            iterable,
            body,
            ..
        } => {
            if let Some(pattern) = &mut item.pattern {
                pattern_expressions(pattern, visit);
            }
            expression(iterable, visit);
            expression(body, visit);
        }
        ExpressionKind::Break { value: inner, .. } | ExpressionKind::Return(inner) => {
            if let Some(inner) = inner {
                expression(inner, visit);
            }
        }
        ExpressionKind::Block(inner) => block(inner, visit),
        ExpressionKind::Tuple(fields)
        | ExpressionKind::Array(fields)
        | ExpressionKind::StdAdt { fields, .. } => expressions(fields, visit),
        ExpressionKind::Adt { fields, base, .. } => {
            for (_, field) in fields {
                expression(field, visit);
            }
            if let Some(base) = base {
                expression(base, visit);
            }
        }
        ExpressionKind::Index { base, index, .. } => {
            expression(base, visit);
            expression(index, visit);
        }
    }
    visit(value);
}
