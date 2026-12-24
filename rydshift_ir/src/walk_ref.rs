//! Read-only walk over IR expressions, avoiding full-body clones when an analysis only inspects
//! expressions without mutating them.

use crate::Module;
use crate::body::{Block, Statement};
use crate::call::ConstArgument;
use crate::coercion::CoercionKind;
use crate::expression::{Expression, ExpressionKind, MatchArm};
use crate::item::{Code, Function, Item, Param};
use crate::pattern::Pattern;

/// Hands `visit` every expression of `module`'s items, each after the expressions in it.
pub fn visit_module<'ir>(module: &'ir Module, visit: &mut dyn FnMut(&'ir Expression)) {
    for item in &module.items {
        visit_item(item, visit);
    }
    for computed in &module.computed {
        visit_expression(&computed.body.value, visit);
    }
}

/// Hands `visit` every expression of `item`'s code, each after the expressions in it.
pub fn visit_item<'ir>(item: &'ir Item, visit: &mut dyn FnMut(&'ir Expression)) {
    match item {
        Item::Constant(constant) => visit_expression(&constant.body.value, visit),
        Item::Function(function) => visit_function(function, visit),
        Item::Trait(trait_item) => {
            for method in &trait_item.methods {
                if let Some(function) = &method.default {
                    visit_function(function, visit);
                }
            }
        }
        Item::Impl(implementation) => {
            for function in &implementation.functions {
                visit_function(function, visit);
            }
            for constant in &implementation.associated_constants {
                visit_expression(&constant.body.value, visit);
            }
        }
        Item::Adt(_) | Item::TypeAlias(_) => {}
    }
}

/// Hands `visit` every expression of `function`'s code, each after the expressions in it.
pub fn visit_function<'ir>(function: &'ir Function, visit: &mut dyn FnMut(&'ir Expression)) {
    match &function.code {
        Code::Body { params, body } => {
            visit_params(params, visit);
            visit_expression(&body.value, visit);
        }
        Code::Declared { params, .. } => visit_params(params, visit),
        Code::Island(island) => {
            for expression in island.expressions() {
                visit_expression(expression, visit);
            }
        }
    }
}

/// Hands `visit` every expression of `value` in post-order, recursing into nested closures.
pub fn visit_expression<'ir>(value: &'ir Expression, visit: &mut dyn FnMut(&'ir Expression)) {
    visit_expression_impl(value, true, visit);
}

/// Hands `visit` every expression of `value` in post-order, stopping at nested closure bodies
/// (still visiting their `captures` and `lent` expressions, which run in the enclosing scope).
pub fn visit_expression_shallow<'ir>(
    value: &'ir Expression,
    visit: &mut dyn FnMut(&'ir Expression),
) {
    visit_expression_impl(value, false, visit);
}

fn visit_params<'ir>(params: &'ir [Param], visit: &mut dyn FnMut(&'ir Expression)) {
    for param in params {
        if let Some(pattern) = &param.pattern {
            visit_pattern(pattern, true, visit);
        }
    }
}

fn visit_block<'ir>(
    block: &'ir Block,
    descend_closures: bool,
    visit: &mut dyn FnMut(&'ir Expression),
) {
    for statement in &block.statements {
        match statement {
            Statement::Expression(value) => visit_expression_impl(value, descend_closures, visit),
            Statement::Let {
                pattern,
                initializer,
                otherwise,
            } => {
                visit_pattern(pattern, descend_closures, visit);
                if let Some(initializer) = initializer {
                    visit_expression_impl(initializer, descend_closures, visit);
                }
                if let Some(otherwise) = otherwise {
                    visit_block(otherwise, descend_closures, visit);
                }
            }
        }
    }
    if let Some(tail) = &block.tail {
        visit_expression_impl(tail, descend_closures, visit);
    }
}

fn visit_pattern<'ir>(
    pattern: &'ir Pattern,
    descend_closures: bool,
    visit: &mut dyn FnMut(&'ir Expression),
) {
    match pattern {
        Pattern::DerefCall { call, pattern, .. } => {
            visit_expression_impl(call, descend_closures, visit);
            visit_pattern(pattern, descend_closures, visit);
        }
        Pattern::Wildcard
        | Pattern::Never
        | Pattern::Binding { .. }
        | Pattern::Literal { .. }
        | Pattern::Range { .. } => {}
        Pattern::BindingAt { pattern, .. } | Pattern::Deref { pattern, .. } => {
            visit_pattern(pattern, descend_closures, visit);
        }
        Pattern::Or { alternatives, .. } => {
            for alternative in alternatives {
                visit_pattern(alternative, descend_closures, visit);
            }
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            for (_, field) in fields {
                visit_pattern(field, descend_closures, visit);
            }
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => {
            for part in prefix.iter().chain(suffix.iter()) {
                visit_pattern(part, descend_closures, visit);
            }
            if let Some(rest) = rest {
                visit_pattern(&rest.pattern, descend_closures, visit);
            }
        }
    }
}

fn visit_slice<'ir>(
    values: &'ir [Expression],
    descend_closures: bool,
    visit: &mut dyn FnMut(&'ir Expression),
) {
    for value in values {
        visit_expression_impl(value, descend_closures, visit);
    }
}

fn visit_expression_impl<'ir>(
    value: &'ir Expression,
    descend_closures: bool,
    visit: &mut dyn FnMut(&'ir Expression),
) {
    match &value.kind {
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
                } = &given.argument
                {
                    visit_expression_impl(built, descend_closures, visit);
                }
            }
        }
        ExpressionKind::Coerce {
            kind: CoercionKind::Wrapping { levels, .. },
            operand,
        } => {
            visit_expression_impl(operand, descend_closures, visit);
            for level in levels {
                for (_, other) in &level.others {
                    visit_expression_impl(other, descend_closures, visit);
                }
            }
        }
        ExpressionKind::Unary { operand, .. }
        | ExpressionKind::Cast(operand)
        | ExpressionKind::Deref(operand)
        | ExpressionKind::Coerce { operand, .. }
        | ExpressionKind::Copy { operand, .. }
        | ExpressionKind::Try { operand, .. } => {
            visit_expression_impl(operand, descend_closures, visit);
        }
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
            visit_expression_impl(lhs, descend_closures, visit);
            visit_expression_impl(rhs, descend_closures, visit);
        }
        ExpressionKind::Let { scrutinee, pattern } => {
            visit_expression_impl(scrutinee, descend_closures, visit);
            visit_pattern(pattern, descend_closures, visit);
        }
        ExpressionKind::Call { call, arguments } => {
            for constant in &call.const_arguments {
                if let ConstArgument::Built {
                    expression: built, ..
                } = constant
                {
                    visit_expression_impl(built, descend_closures, visit);
                }
            }
            if let Some(provided) = &call.provided {
                visit_slice(&provided.operands, descend_closures, visit);
            }
            visit_slice(arguments, descend_closures, visit);
        }
        ExpressionKind::CallValue {
            callee, arguments, ..
        } => {
            visit_expression_impl(callee, descend_closures, visit);
            visit_slice(arguments, descend_closures, visit);
        }
        ExpressionKind::Closure {
            params,
            body,
            captures,
            lent,
            ..
        } => {
            for capture in captures.iter().chain(lent.iter()) {
                visit_expression_impl(&capture.value, descend_closures, visit);
            }
            if descend_closures {
                for param in params {
                    if let Some(pattern) = &param.pattern {
                        visit_pattern(pattern, true, visit);
                    }
                }
                visit_expression_impl(body, true, visit);
            }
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
        | ExpressionKind::IntegerCrossing { value: inner, .. } => {
            visit_expression_impl(inner, descend_closures, visit);
        }
        ExpressionKind::If {
            condition,
            then,
            otherwise,
            ..
        } => {
            visit_expression_impl(condition, descend_closures, visit);
            visit_expression_impl(then, descend_closures, visit);
            if let Some(otherwise) = otherwise {
                visit_expression_impl(otherwise, descend_closures, visit);
            }
        }
        ExpressionKind::Match { scrutinee, arms } => {
            visit_expression_impl(scrutinee, descend_closures, visit);
            for MatchArm {
                pattern,
                guard,
                body,
            } in arms
            {
                visit_pattern(pattern, descend_closures, visit);
                if let Some(guard) = guard {
                    visit_expression_impl(guard, descend_closures, visit);
                }
                visit_expression_impl(body, descend_closures, visit);
            }
        }
        ExpressionKind::For {
            item,
            iterable,
            body,
            ..
        } => {
            if let Some(pattern) = &item.pattern {
                visit_pattern(pattern, descend_closures, visit);
            }
            visit_expression_impl(iterable, descend_closures, visit);
            visit_expression_impl(body, descend_closures, visit);
        }
        ExpressionKind::Break { value: inner, .. } | ExpressionKind::Return(inner) => {
            if let Some(inner) = inner {
                visit_expression_impl(inner, descend_closures, visit);
            }
        }
        ExpressionKind::Block(inner) => visit_block(inner, descend_closures, visit),
        ExpressionKind::Tuple(fields)
        | ExpressionKind::Array(fields)
        | ExpressionKind::StdAdt { fields, .. } => visit_slice(fields, descend_closures, visit),
        ExpressionKind::Adt { fields, base, .. } => {
            for (_, field) in fields {
                visit_expression_impl(field, descend_closures, visit);
            }
            if let Some(base) = base {
                visit_expression_impl(base, descend_closures, visit);
            }
        }
        ExpressionKind::Index { base, index, .. } => {
            visit_expression_impl(base, descend_closures, visit);
            visit_expression_impl(index, descend_closures, visit);
        }
    }
    visit(value);
}
