//! Moves and captures of body locals.

mod initialization;
mod parts;

use initialization::mark_uninitialized;
use parts::taken_parts;

use crate::ir::body::{
    Block, Local, MoveSite, PartialMove, Statement, UnsupportedMove, UnsupportedMoveKind,
};
use crate::ir::expression::{CallReceiver, Expression, ExpressionKind, PlaceStep};
use crate::ir::pattern::{BindingRead, Pattern};
use crate::ir::symbol::{LocalId, SpanId};
use crate::ir::types::{Captures, Type};

#[derive(Clone, Copy, PartialEq, Eq)]
enum PatternMove {
    None,
    Whole,
    Partial,
}

/// What a body moves that is not a whole local.
#[derive(Default)]
pub(super) struct Moves {
    pub(super) unsupported: Vec<UnsupportedMove>,
    pub(super) partial: Vec<PartialMove>,
}

pub(super) fn record_local_usage(expression: &Expression, locals: &mut [Local]) -> Moves {
    let mut moves = Moves::default();
    visit_value(expression, locals, &mut moves);
    moves
}

pub(super) fn pattern_moves(pattern: &Pattern) -> bool {
    initialization::pattern_moves(pattern)
}

fn pattern_move(pattern: &Pattern) -> PatternMove {
    match pattern {
        Pattern::Binding { read, .. } | Pattern::BindingAt { read, .. }
            if matches!(read, BindingRead::Move) =>
        {
            PatternMove::Whole
        }
        Pattern::Binding { .. } => PatternMove::None,
        Pattern::BindingAt { pattern, .. } | Pattern::Deref { pattern, .. } => {
            partial_if_moved(pattern)
        }
        Pattern::Or(patterns) => alternatives_move(patterns),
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
        Pattern::Wildcard | Pattern::Literal { .. } | Pattern::Range { .. } => PatternMove::None,
    }
}

/// What matching one value against alternative patterns moves out of it.
fn alternatives_move<'pattern>(
    patterns: impl IntoIterator<Item = &'pattern Pattern>,
) -> PatternMove {
    let mut moves = patterns.into_iter().map(pattern_move);
    match moves.next() {
        Some(first) => moves.fold(first, merge_alternative_moves),
        None => PatternMove::None,
    }
}

/// Whether matching a value against these alternatives takes all of it, whichever one matches.
pub(super) fn takes_whole<'pattern>(patterns: impl IntoIterator<Item = &'pattern Pattern>) -> bool {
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

pub(super) fn record_capture(local: LocalId, span: SpanId, locals: &mut [Local]) {
    if let Some(declared) = locals.get_mut(local.0)
        && declared.usage.capture.is_none()
    {
        declared.usage.capture = Some(span);
        // The closure owns it from where it is made.
        declared.usage.moves.push(span);
    }
}

fn record_move(local: LocalId, span: SpanId, locals: &mut [Local]) {
    if let Some(declared) = locals.get_mut(local.0)
        && !declared.usage.moves.contains(&span)
    {
        declared.usage.moves.push(span);
    }
}

/// Records what patterns take out of a part of a local they are matched against, each at
/// its own site. False when the scrutinee is not such a part, when the patterns take
/// nothing or all of it, or when one takes something that is not a part of its own.
fn record_taken<'pattern>(
    scrutinee: &Expression,
    patterns: impl IntoIterator<Item = (&'pattern Pattern, MoveSite)>,
    locals: &mut [Local],
    moves: &mut Moves,
) -> bool {
    let Some((local, base)) = scrutinee.part_of_local() else {
        return false;
    };
    let patterns: Vec<(&Pattern, MoveSite)> = patterns.into_iter().collect();
    if alternatives_move(patterns.iter().map(|(pattern, _)| *pattern)) != PatternMove::Partial {
        return false;
    }
    let mut taken = Vec::new();
    for (pattern, site) in patterns {
        let Some(parts) = taken_parts(pattern) else {
            return false;
        };
        for part in parts {
            let mut path = base.clone();
            path.extend(part);
            taken.push(PartialMove { site, local, path });
        }
    }
    moves.partial.extend(taken);
    visit_place(scrutinee, locals, moves);
    true
}

/// The condition of an `if`. An `if let` takes parts of what it matches when the code it
/// guards, which has the span `then`, is entered.
fn visit_condition(condition: &Expression, then: SpanId, locals: &mut [Local], moves: &mut Moves) {
    if let ExpressionKind::Let { scrutinee, pattern } = &condition.kind {
        if !record_taken(
            scrutinee,
            [(pattern, MoveSite::Matched(then))],
            locals,
            moves,
        ) {
            visit_pattern_input(pattern, scrutinee, locals, moves);
        }
    } else if let ExpressionKind::Logical { lhs, rhs, .. } = &condition.kind {
        visit_condition(lhs, then, locals, moves);
        visit_condition(rhs, then, locals, moves);
    } else {
        visit_value(condition, locals, moves);
    }
}

fn root_local(expression: &Expression) -> Option<LocalId> {
    match expression.place_step()? {
        PlaceStep::Local(local) => Some(local),
        PlaceStep::Field(base)
        | PlaceStep::StdField(base)
        | PlaceStep::Index { base, .. }
        | PlaceStep::Copy(base) => root_local(base),
        PlaceStep::Deref(_) => None,
    }
}

fn visit_pattern_input(
    pattern: &Pattern,
    expression: &Expression,
    locals: &mut [Local],
    moves: &mut Moves,
) {
    visit_matched(pattern_move(pattern), expression, locals, moves);
}

/// The scrutinee of patterns that move `moved` out of it.
fn visit_matched(
    moved: PatternMove,
    expression: &Expression,
    locals: &mut [Local],
    moves: &mut Moves,
) {
    match moved {
        PatternMove::Whole => visit_value(expression, locals, moves),
        // A value that is not a place and that no scope holds is taken apart completely: the
        // patterns move every part of it that has a destructor.
        PatternMove::Partial if consumed_value(expression) => {
            visit_value(expression, locals, moves);
        }
        PatternMove::Partial => {
            let kind = root_local(expression)
                .map_or(UnsupportedMoveKind::Place, UnsupportedMoveKind::Partial);
            moves.unsupported.push(UnsupportedMove {
                span: expression.span,
                kind,
            });
            visit_place(expression, locals, moves);
        }
        PatternMove::None => visit_held(expression, locals, moves),
    }
}

/// Whether `expression` is a value no place and no scope owns.
fn consumed_value(expression: &Expression) -> bool {
    let value = if let ExpressionKind::Scope { value, .. } = &expression.kind {
        value.as_ref()
    } else {
        expression
    };
    expression.place_step().is_none() && !matches!(value.kind, ExpressionKind::Temporary { .. })
}

/// A place a pattern or a projection reads without moving it. A temporary there stays owned by
/// its scope.
fn visit_held(expression: &Expression, locals: &mut [Local], moves: &mut Moves) {
    let value = if let ExpressionKind::Scope { value, .. } = &expression.kind {
        value.as_ref()
    } else {
        expression
    };
    let temporary = matches!(value.kind, ExpressionKind::Temporary { .. });
    if expression.place_step().is_none() && !temporary {
        moves.unsupported.push(UnsupportedMove {
            span: expression.span,
            kind: UnsupportedMoveKind::Temporary,
        });
    }
    visit_place(expression, locals, moves);
}

fn visit_block(block: &Block, locals: &mut [Local], moves: &mut Moves) {
    for statement in &block.statements {
        match statement {
            Statement::Let {
                pattern,
                initializer,
                otherwise,
            } => {
                if let Some(initializer) = initializer {
                    // A pattern that always matches takes its parts where the initializer is
                    // read; one with an `else` takes them once it has matched.
                    let site = if otherwise.is_some() {
                        MoveSite::Matched(initializer.span)
                    } else {
                        MoveSite::Evaluated(initializer.span)
                    };
                    if !record_taken(initializer, [(pattern, site)], locals, moves) {
                        visit_pattern_input(pattern, initializer, locals, moves);
                    }
                } else {
                    mark_uninitialized(pattern, locals);
                }
                if let Some(otherwise) = otherwise {
                    visit_block(otherwise, locals, moves);
                }
            }
            Statement::Expression(expression) => visit_value(expression, locals, moves),
        }
    }
    if let Some(tail) = &block.tail {
        visit_value(tail, locals, moves);
    }
}

fn visit_place(expression: &Expression, locals: &mut [Local], moves: &mut Moves) {
    match expression.place_step() {
        Some(PlaceStep::Local(_)) => {}
        Some(PlaceStep::Copy(inner)) => visit_place(inner, locals, moves),
        Some(PlaceStep::Deref(inner) | PlaceStep::Field(inner) | PlaceStep::StdField(inner)) => {
            visit_held(inner, locals, moves);
        }
        Some(PlaceStep::Index { base, index }) => {
            visit_held(base, locals, moves);
            visit_value(index, locals, moves);
        }
        None => visit_value(expression, locals, moves),
    }
}

fn visit_move(expression: &Expression, locals: &mut [Local], moves: &mut Moves) {
    // A value without a size is never moved: it is only reached where it lies.
    if matches!(
        expression.ty,
        Type::TraitObject(_)
            | Type::Slice(_)
            | Type::Str
            | Type::Function {
                captures: Captures::Unknown,
                ..
            }
    ) {
        visit_place(expression, locals, moves);
        return;
    }
    match expression.place_step() {
        Some(PlaceStep::Local(local)) => record_move(local, expression.span, locals),
        // A field of a local moves on its own, and the rest of the local stays.
        Some(PlaceStep::Field(_)) => {
            match expression.part_of_local() {
                Some((local, path)) => moves.partial.push(PartialMove {
                    site: MoveSite::Evaluated(expression.span),
                    local,
                    path,
                }),
                None => {
                    let kind = root_local(expression)
                        .map_or(UnsupportedMoveKind::Place, UnsupportedMoveKind::Partial);
                    moves.unsupported.push(UnsupportedMove {
                        span: expression.span,
                        kind,
                    });
                }
            }
            visit_place(expression, locals, moves);
        }
        Some(PlaceStep::Deref(_) | PlaceStep::Index { .. } | PlaceStep::StdField(_)) => {
            moves.unsupported.push(UnsupportedMove {
                span: expression.span,
                kind: UnsupportedMoveKind::Place,
            });
            visit_place(expression, locals, moves);
        }
        Some(PlaceStep::Copy(operand)) => visit_place(operand, locals, moves),
        None => visit_value(expression, locals, moves),
    }
}

fn visit_value(expression: &Expression, locals: &mut [Local], moves: &mut Moves) {
    match &expression.kind {
        ExpressionKind::Local(_)
        | ExpressionKind::Deref(_)
        | ExpressionKind::Index { .. }
        | ExpressionKind::TupleField { .. }
        | ExpressionKind::Field { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::Copy { .. } => visit_move(expression, locals, moves),
        ExpressionKind::Unary { operand, .. }
        | ExpressionKind::Cast(operand)
        | ExpressionKind::Yield(operand)
        | ExpressionKind::Scope { value: operand, .. }
        | ExpressionKind::Temporary { value: operand, .. }
        | ExpressionKind::Coerce { operand, .. }
        | ExpressionKind::Try { operand, .. } => visit_value(operand, locals, moves),
        ExpressionKind::Binary { lhs, rhs, .. }
        | ExpressionKind::Logical { lhs, rhs, .. }
        | ExpressionKind::Range {
            start: lhs,
            end: rhs,
        } => {
            visit_value(lhs, locals, moves);
            visit_value(rhs, locals, moves);
        }
        ExpressionKind::Let { scrutinee, pattern } => {
            visit_pattern_input(pattern, scrutinee, locals, moves);
        }
        ExpressionKind::Call { arguments, .. } => {
            for argument in arguments {
                visit_value(argument, locals, moves);
            }
        }
        ExpressionKind::CallValue {
            callee,
            arguments,
            receiver,
        } => {
            match receiver {
                CallReceiver::Borrowed => visit_place(callee, locals, moves),
                CallReceiver::Consumed => visit_value(callee, locals, moves),
            }
            for argument in arguments {
                visit_value(argument, locals, moves);
            }
        }
        ExpressionKind::Closure { body, .. } => visit_value(body, locals, moves),
        ExpressionKind::If {
            condition,
            then,
            otherwise,
            ..
        } => {
            visit_condition(condition, then.span, locals, moves);
            visit_value(then, locals, moves);
            if let Some(otherwise) = otherwise {
                visit_value(otherwise, locals, moves);
            }
        }
        ExpressionKind::Match { scrutinee, arms } => {
            // Each arm takes its parts when it is the one entered.
            let taken = arms
                .iter()
                .map(|arm| (&arm.pattern, MoveSite::Matched(arm.body.span)));
            if !record_taken(scrutinee, taken, locals, moves) {
                let moved = alternatives_move(arms.iter().map(|arm| &arm.pattern));
                visit_matched(moved, scrutinee, locals, moves);
            }
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    visit_value(guard, locals, moves);
                }
                visit_value(&arm.body, locals, moves);
            }
        }
        ExpressionKind::For { iterable, body, .. } => {
            visit_value(iterable, locals, moves);
            visit_value(body, locals, moves);
        }
        ExpressionKind::Loop { body, .. } => visit_value(body, locals, moves),
        ExpressionKind::Break { value, .. } | ExpressionKind::Return(value) => {
            if let Some(value) = value {
                visit_value(value, locals, moves);
            }
        }
        ExpressionKind::Block(block) => visit_block(block, locals, moves),
        ExpressionKind::Assign { target, value }
        | ExpressionKind::AssignOp { target, value, .. } => {
            visit_place(target, locals, moves);
            visit_value(value, locals, moves);
        }
        ExpressionKind::Borrow { place, .. } => visit_place(place, locals, moves),
        ExpressionKind::Tuple(fields)
        | ExpressionKind::Array(fields)
        | ExpressionKind::StdAdt { fields, .. } => {
            for field in fields {
                visit_value(field, locals, moves);
            }
        }
        ExpressionKind::Repeat { value, .. } => visit_value(value, locals, moves),
        ExpressionKind::Adt { fields, base, .. } => {
            for (_, field) in fields {
                visit_value(field, locals, moves);
            }
            if let Some(base) = base {
                visit_value(base, locals, moves);
            }
        }
        ExpressionKind::FormatArguments { arguments, .. } => {
            visit_value(arguments, locals, moves);
        }
        ExpressionKind::Literal(_)
        | ExpressionKind::Item(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::StdFunction(_)
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Continue { .. } => {}
    }
}
