//! Binding reconciliation for alternatives in an or-pattern.

use rustc_data_structures::fx::FxHashMap;
use rydshift_ir::body::Local;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::symbol::LocalId;

pub(super) fn collect_pattern_bindings(
    pattern: &Pattern,
    locals: &[Local],
    bindings: &mut FxHashMap<String, LocalId>,
) {
    match pattern {
        Pattern::Binding { local, .. } => {
            if let Some(declared) = locals.get(local.0) {
                bindings.insert(declared.name.clone(), *local);
            }
        }
        Pattern::BindingAt { local, pattern, .. } => {
            if let Some(declared) = locals.get(local.0) {
                bindings.insert(declared.name.clone(), *local);
            }
            collect_pattern_bindings(pattern, locals, bindings);
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            for (_, field) in fields {
                collect_pattern_bindings(field, locals, bindings);
            }
        }
        Pattern::Or {
            alternatives: patterns,
            ..
        } => {
            for pattern in patterns {
                collect_pattern_bindings(pattern, locals, bindings);
            }
        }
        Pattern::Slice {
            kind: _,
            prefix,
            rest,
            suffix,
        } => {
            for pattern in prefix
                .iter()
                .chain(rest.iter().map(|rest| rest.pattern.as_ref()))
                .chain(suffix)
            {
                collect_pattern_bindings(pattern, locals, bindings);
            }
        }
        // Dereference patterns are transparent to binding reconciliation.
        Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
            collect_pattern_bindings(pattern, locals, bindings);
        }
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {}
    }
}

pub(super) fn replace_pattern_bindings(
    pattern: &mut Pattern,
    locals: &[Local],
    bindings: &FxHashMap<String, LocalId>,
) {
    match pattern {
        Pattern::Binding { local, .. } => {
            if let Some(replacement) = locals
                .get(local.0)
                .and_then(|declared| bindings.get(&declared.name))
            {
                *local = *replacement;
            }
        }
        Pattern::BindingAt { local, pattern, .. } => {
            if let Some(replacement) = locals
                .get(local.0)
                .and_then(|declared| bindings.get(&declared.name))
            {
                *local = *replacement;
            }
            replace_pattern_bindings(pattern, locals, bindings);
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            for (_, field) in fields {
                replace_pattern_bindings(field, locals, bindings);
            }
        }
        Pattern::Or {
            alternatives: patterns,
            ..
        } => {
            for pattern in patterns {
                replace_pattern_bindings(pattern, locals, bindings);
            }
        }
        Pattern::Slice {
            kind: _,
            prefix,
            rest,
            suffix,
        } => {
            for pattern in prefix
                .iter_mut()
                .chain(rest.iter_mut().map(|rest| rest.pattern.as_mut()))
                .chain(suffix)
            {
                replace_pattern_bindings(pattern, locals, bindings);
            }
        }
        // Dereference patterns are transparent to binding reconciliation.
        Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
            replace_pattern_bindings(pattern, locals, bindings);
        }
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {}
    }
}
