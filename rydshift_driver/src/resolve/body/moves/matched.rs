//! What matching a value against patterns moves out of it.

use rydshift_ir::pattern::{BindingRead, Pattern};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PatternMove {
    None,
    Whole,
    Partial,
}

pub(super) fn pattern_move(pattern: &Pattern) -> PatternMove {
    match pattern {
        Pattern::Binding { read, .. } | Pattern::BindingAt { read, .. }
            if matches!(read, BindingRead::Move | BindingRead::Relocated(_)) =>
        {
            PatternMove::Whole
        }
        Pattern::Binding { .. } => PatternMove::None,
        Pattern::BindingAt { pattern, .. } | Pattern::Deref { pattern, .. } => {
            partial_if_moved(pattern)
        }
        Pattern::Or {
            alternatives: patterns,
            ..
        } => alternatives_move(patterns),
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            if fields
                .iter()
                .any(|(_, field)| pattern_move(field) != PatternMove::None)
            {
                PatternMove::Partial
            } else {
                PatternMove::None
            }
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => {
            let moves_field = prefix
                .iter()
                .chain(suffix)
                .any(|field| pattern_move(field) != PatternMove::None)
                || rest
                    .as_ref()
                    .is_some_and(|rest| pattern_move(&rest.pattern) != PatternMove::None);
            if moves_field {
                PatternMove::Partial
            } else {
                PatternMove::None
            }
        }
        // Nothing moves out of what a `deref` gives a reference to: only a box's pattern
        // moves, and it is the pattern of what the box holds.
        Pattern::Wildcard
        | Pattern::Never
        | Pattern::Literal { .. }
        | Pattern::Range { .. }
        | Pattern::DerefCall { .. } => PatternMove::None,
    }
}

/// What matching one value against alternative patterns moves out of it.
pub(super) fn alternatives_move<'pattern>(
    patterns: impl IntoIterator<Item = &'pattern Pattern>,
) -> PatternMove {
    let mut moves = patterns.into_iter().map(pattern_move);
    match moves.next() {
        Some(first) => moves.fold(first, merge_alternative_moves),
        None => PatternMove::None,
    }
}

/// Whether matching a value against these alternatives takes all of it, whichever one matches.
pub(in crate::resolve::body) fn takes_whole<'pattern>(
    patterns: impl IntoIterator<Item = &'pattern Pattern>,
) -> bool {
    alternatives_move(patterns) == PatternMove::Whole
}

fn partial_if_moved(pattern: &Pattern) -> PatternMove {
    match pattern_move(pattern) {
        PatternMove::None => PatternMove::None,
        PatternMove::Whole | PatternMove::Partial => PatternMove::Partial,
    }
}

fn merge_alternative_moves(left: PatternMove, right: PatternMove) -> PatternMove {
    match (left, right) {
        (PatternMove::Partial, _)
        | (_, PatternMove::Partial)
        | (PatternMove::Whole, PatternMove::None)
        | (PatternMove::None, PatternMove::Whole) => PatternMove::Partial,
        (PatternMove::Whole, PatternMove::Whole) => PatternMove::Whole,
        (PatternMove::None, PatternMove::None) => PatternMove::None,
    }
}
