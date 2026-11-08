//! Initialization facts carried by bindings.

use rydshift_ir::body::{Local, LocalInitialization};
use rydshift_ir::pattern::Pattern;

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
        Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
            mark_uninitialized(pattern, locals);
        }
        Pattern::Or {
            alternatives: patterns,
            ..
        } => {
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
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {}
    }
}
