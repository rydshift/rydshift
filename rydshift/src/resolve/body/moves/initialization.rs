//! Initialization facts carried by bindings.

use crate::ir::body::{Local, LocalInitialization};
use crate::ir::pattern::{BindingRead, Pattern};

pub(super) fn pattern_moves(pattern: &Pattern) -> bool {
    match pattern {
        Pattern::Binding { read, .. } => matches!(read, BindingRead::Move),
        Pattern::BindingAt { read, pattern, .. } => {
            matches!(read, BindingRead::Move) || pattern_moves(pattern)
        }
        Pattern::Deref { pattern, .. } => pattern_moves(pattern),
        Pattern::Or(patterns) => patterns.iter().any(pattern_moves),
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            fields.iter().any(|(_, field)| pattern_moves(field))
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => {
            prefix.iter().chain(suffix).any(pattern_moves)
                || rest
                    .as_ref()
                    .is_some_and(|rest| pattern_moves(&rest.pattern))
        }
        Pattern::Wildcard | Pattern::Literal { .. } | Pattern::Range { .. } => false,
    }
}

pub(super) fn mark_uninitialized(pattern: &Pattern, locals: &mut [Local]) {
    match pattern {
        Pattern::Binding { local, .. } => {
            if let Some(declared) = locals.get_mut(local.0) {
                declared.usage.initialization = LocalInitialization::Uninitialized;
            }
        }
        Pattern::BindingAt { local, pattern, .. } => {
            if let Some(declared) = locals.get_mut(local.0) {
                declared.usage.initialization = LocalInitialization::Uninitialized;
            }
            mark_uninitialized(pattern, locals);
        }
        Pattern::Deref { pattern, .. } => mark_uninitialized(pattern, locals),
        Pattern::Or(patterns) => {
            if let Some(pattern) = patterns.first() {
                mark_uninitialized(pattern, locals);
            }
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            for (_, field) in fields {
                mark_uninitialized(field, locals);
            }
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => {
            for pattern in prefix.iter().chain(suffix) {
                mark_uninitialized(pattern, locals);
            }
            if let Some(rest) = rest {
                mark_uninitialized(&rest.pattern, locals);
            }
        }
        Pattern::Wildcard | Pattern::Literal { .. } | Pattern::Range { .. } => {}
    }
}
