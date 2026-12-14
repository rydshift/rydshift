//! What a pattern binds.

use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::LocalId;

/// Each local `pattern` binds, with how it binds it, in the order the pattern writes them.
pub(in crate::body) fn bound_locals(pattern: &Pattern) -> Vec<(LocalId, &BindingRead)> {
    match pattern {
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {
            Vec::new()
        }
        Pattern::Binding { local, read } => vec![(*local, read)],
        Pattern::BindingAt {
            local,
            read,
            pattern,
        } => std::iter::once((*local, read))
            .chain(bound_locals(pattern))
            .collect(),
        Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
            bound_locals(pattern)
        }
        // Every alternative binds the same locals.
        Pattern::Or { alternatives, .. } => {
            alternatives.first().map(bound_locals).unwrap_or_default()
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            fields
                .iter()
                .flat_map(|(_, field)| bound_locals(field))
                .collect()
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => prefix
            .iter()
            .chain(rest.iter().map(|rest| rest.pattern.as_ref()))
            .chain(suffix)
            .flat_map(bound_locals)
            .collect(),
    }
}
