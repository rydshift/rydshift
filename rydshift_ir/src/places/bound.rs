//! The parts patterns bind by reference, which lie in what is matched where the driver says
//! (`crate::body::BoundPart`).

use super::roots::{PlaceRoot, place_root, referring_local, scoped_value};
use crate::body::{Block, Body, BoundPart, Statement};
use crate::expression::{Expression, ExpressionKind};
use crate::pattern::{BindingRead, Pattern};
use crate::symbol::LocalId;
use crate::types::Type;

/// Which of what a pattern binds is asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reaching {
    /// All of it.
    All,
    /// What no further reference is gone through to.
    Beside,
}

/// The locals `pattern` binds by reference, of those `reaching` says.
fn reference_bindings(pattern: &Pattern, reaching: Reaching, found: &mut Vec<LocalId>) {
    if reaching == Reaching::Beside
        && matches!(pattern, Pattern::Deref { .. } | Pattern::DerefCall { .. })
    {
        return;
    }
    match pattern {
        Pattern::Binding { local, read } | Pattern::BindingAt { local, read, .. } => {
            if matches!(read, BindingRead::Shared | BindingRead::Mutable) {
                found.push(*local);
            }
            if let Pattern::BindingAt { pattern, .. } = pattern {
                reference_bindings(pattern, reaching, found);
            }
        }
        Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
            reference_bindings(pattern, reaching, found);
        }
        Pattern::Or { alternatives, .. } => {
            for alternative in alternatives {
                reference_bindings(alternative, reaching, found);
            }
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            for (_, field) in fields {
                reference_bindings(field, reaching, found);
            }
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => {
            for part in prefix.iter().chain(suffix) {
                reference_bindings(part, reaching, found);
            }
            if let Some(rest) = rest {
                reference_bindings(&rest.pattern, reaching, found);
            }
        }
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {}
    }
}

/// The parts of what they match that `patterns` bind by reference and `body` says where lie, with
/// the type of each, each local once.
pub fn bound_parts<'pattern>(
    body: &Body,
    patterns: impl Iterator<Item = &'pattern Pattern>,
) -> Vec<(BoundPart, &Type, bool)> {
    parts_of(body, patterns, Reaching::All)
        .into_iter()
        .filter(|(part, _, _)| !part.nested)
        .collect()
}

/// The parts `pattern` binds by reference of what a reference refers to that it is matched
/// against behind, with the type of each: those no further reference is gone through to.
pub fn parts_behind<'body>(body: &'body Body, pattern: &Pattern) -> Vec<(BoundPart, &'body Type)> {
    parts_of(body, std::iter::once(pattern), Reaching::Beside)
        .into_iter()
        .filter(|(part, _, _)| part.nested)
        .map(|(part, pointee, _)| (part, pointee))
        .collect()
}

fn parts_of<'body, 'pattern>(
    body: &'body Body,
    patterns: impl Iterator<Item = &'pattern Pattern>,
    reaching: Reaching,
) -> Vec<(BoundPart, &'body Type, bool)> {
    let mut locals = Vec::new();
    patterns.for_each(|pattern| reference_bindings(pattern, reaching, &mut locals));
    locals.sort_unstable();
    locals.dedup();
    locals
        .into_iter()
        .filter_map(|local| {
            let part = body.bound_part(local)?;
            let Type::Reference { mutable, pointee } = &body.local(local)?.ty else {
                return None;
            };
            Some((part, pointee.as_ref(), *mutable))
        })
        .collect()
}

/// Whether naming `matched`, a reference, again runs nothing: a local, or a borrow of a place.
pub fn names_reference(matched: &Expression) -> bool {
    let matched = scoped_value(matched);
    if referring_local(matched).is_some() {
        return true;
    }
    if let ExpressionKind::Coerce { operand, .. } = &matched.kind {
        return names_reference(operand);
    }
    if let ExpressionKind::Borrow { place, .. } = &matched.kind {
        return place_root(place).is_some_and(|(root, _)| match root {
            PlaceRoot::Variable(_) => true,
            PlaceRoot::Referred(inner) => referring_local(inner).is_some(),
            PlaceRoot::Element(_) => false,
        });
    }
    false
}

/// The patterns `expression` matches a value against, with the value, where it does.
pub(super) fn matches_of(expression: &Expression) -> Vec<(&Expression, Vec<&Pattern>)> {
    if let ExpressionKind::Match { scrutinee, arms } = &expression.kind {
        return vec![(scrutinee, arms.iter().map(|arm| &arm.pattern).collect())];
    }
    if let ExpressionKind::Let { scrutinee, pattern } = &expression.kind {
        return vec![(scrutinee, vec![pattern])];
    }
    let ExpressionKind::Block(Block { statements, .. }) = &expression.kind else {
        return Vec::new();
    };
    statements
        .iter()
        .filter_map(|statement| {
            if let Statement::Let {
                pattern,
                initializer: Some(initializer),
                ..
            } = statement
            {
                Some((initializer.as_ref(), vec![pattern]))
            } else {
                None
            }
        })
        .collect()
}

/// What the address of `part`, bound of `matched`, is read from: the variable that holds it, or
/// the reference local it is reached through. `None` where the back end names neither.
pub(super) fn bound_root(matched: &Expression, part: &BoundPart) -> Option<BoundRoot> {
    let matched = scoped_value(matched);
    let place = if part.referred {
        if let Some(local) = referring_local(matched) {
            return Some(BoundRoot::Referring(local));
        }
        let ExpressionKind::Borrow { place, .. } = &matched.kind else {
            return None;
        };
        place
    } else {
        matched
    };
    match place_root(place)?.0 {
        PlaceRoot::Variable(local) => Some(BoundRoot::Variable(local)),
        PlaceRoot::Referred(inner) => referring_local(inner).map(BoundRoot::Referring),
        PlaceRoot::Element(_) => None,
    }
}

/// What the address of a bound part is read from.
pub(super) enum BoundRoot {
    Variable(LocalId),
    Referring(LocalId),
}
