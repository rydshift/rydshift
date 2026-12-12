//! Moves and captures of body locals.

mod initialization;
pub(super) mod matched;
mod parts;

use initialization::mark_uninitialized;
use matched::{PatternMove, alternatives_move, pattern_move};
use parts::taken_parts;
use rydshift_ir::body::{
    Block, Local, MoveSite, PartStep, PartialMove, Statement, UnsupportedMove, UnsupportedMoveKind,
};
use rydshift_ir::expression::{CallReceiver, Expression, ExpressionKind, PlaceStep};
use rydshift_ir::item::Param;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{Captures, Type};

/// What a body moves that is not a whole local.
#[derive(Default)]
pub(super) struct Moves {
    pub(super) unsupported: Vec<UnsupportedMove>,
    pub(super) partial: Vec<PartialMove>,
}

pub(super) fn record_local_usage(
    params: &[Param],
    expression: &Expression,
    locals: &mut [Local],
) -> Moves {
    let mut moves = Moves::default();
    for param in params {
        visit_binder(param, locals, &mut moves);
    }
    visit_value(expression, locals, &mut moves);
    moves
}

/// A parameter, or the item of a loop: its pattern takes what it binds out of the local where
/// it is bound, as a `let` takes it out of its initializer.
fn visit_binder(binder: &Param, locals: &mut [Local], moves: &mut Moves) {
    let Some(pattern) = &binder.pattern else {
        return;
    };
    let scrutinee = binder.scrutinee();
    if !record_taken(
        &scrutinee,
        [(pattern, MoveSite::Evaluated(binder.span))],
        locals,
        moves,
    ) {
        visit_pattern_input(pattern, &scrutinee, locals, moves);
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
    let Some((local, base)) = matched_local(scrutinee) else {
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
            path.extend(part.path);
            taken.push(PartialMove {
                site,
                through: part.through,
                local,
                path,
            });
        }
    }
    moves.partial.extend(taken);
    // What the patterns leave of the place stays there: the place is read, not moved, through
    // the scopes around it.
    visit_place(scoped_value(scrutinee), locals, moves);
    true
}

/// The local a pattern takes parts from: an ordinary local or the hidden local that owns a
/// temporary until its scope ends.
fn matched_local(expression: &Expression) -> Option<(LocalId, Vec<PartStep>)> {
    // Scope expressions do not change the place whose parts a pattern takes.
    let value = scoped_value(expression);
    if let Some(local) = value.part_of_local() {
        return Some(local);
    }
    let ExpressionKind::Temporary { local, .. } = &value.kind else {
        return None;
    };
    Some((*local, Vec::new()))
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
    let value = scoped_value(expression);
    expression.place_step().is_none() && !matches!(value.kind, ExpressionKind::Temporary { .. })
}

/// A place a pattern or a projection reads without moving it. A temporary there stays owned by
/// its scope.
fn visit_held(expression: &Expression, locals: &mut [Local], moves: &mut Moves) {
    let value = scoped_value(expression);
    let temporary = matches!(value.kind, ExpressionKind::Temporary { .. });
    if expression.place_step().is_none() && !temporary {
        moves.unsupported.push(UnsupportedMove {
            span: expression.span,
            kind: UnsupportedMoveKind::Temporary,
        });
    }
    visit_place(expression, locals, moves);
}

fn scoped_value(mut expression: &Expression) -> &Expression {
    while let ExpressionKind::Scope { value, .. } = &expression.kind {
        expression = value;
    }
    expression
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
        Some(PlaceStep::Field(_) | PlaceStep::StdField(_)) => {
            match expression.part_of_local() {
                Some((local, path)) => moves.partial.push(PartialMove {
                    site: MoveSite::Evaluated(expression.span),
                    through: Vec::new(),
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
        Some(PlaceStep::Deref(_)) if let Some((local, span)) = boxed_local(expression) => {
            record_move(local, span, locals);
        }
        // What a box in a part of a local holds moves out as that part does.
        Some(PlaceStep::Deref(_)) if let Some((local, path)) = expression.part_of_local() => {
            moves.partial.push(PartialMove {
                site: MoveSite::Evaluated(expression.span),
                through: Vec::new(),
                local,
                path,
            });
            visit_place(expression, locals, moves);
        }
        Some(PlaceStep::Deref(_) | PlaceStep::Index { .. }) => {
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

/// The local whose box, or box of boxes, a move out of `expression` empties, and where that
/// local is read. A box is the value it holds, so the move takes the local whole.
fn boxed_local(expression: &Expression) -> Option<(LocalId, SpanId)> {
    match &expression.kind {
        ExpressionKind::Local(local) => Some((*local, expression.span)),
        ExpressionKind::Deref(boxed) if matches!(boxed.ty, Type::Std(StdType::Box, _)) => {
            boxed_local(boxed)
        }
        _ => None,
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
        ExpressionKind::Computed { .. } => {}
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
            ..
        } => {
            match receiver {
                CallReceiver::Borrowed => visit_place(callee, locals, moves),
                CallReceiver::Consumed => visit_value(callee, locals, moves),
            }
            for argument in arguments {
                visit_value(argument, locals, moves);
            }
        }
        ExpressionKind::Closure {
            params,
            body,
            captures,
            lent,
            ..
        } => {
            // What it takes is read where it is made, and what it borrows is left in place.
            for capture in captures {
                visit_value(&capture.value, locals, moves);
            }
            for capture in lent {
                visit_place(&capture.value, locals, moves);
            }
            for param in params {
                visit_binder(param, locals, moves);
            }
            visit_value(body, locals, moves);
        }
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
        ExpressionKind::For {
            item,
            iterable,
            body,
            ..
        } => {
            visit_value(iterable, locals, moves);
            visit_binder(item, locals, moves);
            visit_value(body, locals, moves);
        }
        ExpressionKind::Loop { body, .. } | ExpressionKind::Labelled { body, .. } => {
            visit_value(body, locals, moves)
        }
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
        ExpressionKind::IntegerCrossing { value, .. } => visit_value(value, locals, moves),
        ExpressionKind::Literal(_)
        | ExpressionKind::Item(_)
        | ExpressionKind::Static(_)
        | ExpressionKind::StaticMut(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Continue { .. } => {}
    }
}
