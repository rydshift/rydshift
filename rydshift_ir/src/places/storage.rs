//! What of a variable raw pointers point at while it, or a part of it, is given a new value. In
//! Rust the place is the same and the pointer reads the new value. A back end whose pointer to a
//! place is the object in it keeps that object: an assignment changes what the object holds, and
//! a value moved out of the place is moved into objects of its own.

use crate::body::{Block, Local, Statement};
use crate::coercion::CoercionKind;
use crate::expression::{CallReceiver, Expression, ExpressionKind, Literal, StdField};
use crate::pattern::{BindingRead, Pattern, SliceKind};
use crate::std_item::StdType;
use crate::symbol::LocalId;
use crate::types::Type;
use crate::walk::children;
use crate::walk_ref::visit_expression;

use super::roots::scoped_value;

/// A step from a place to a part of it that lies within it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageStep {
    /// A field of a struct or of a tuple.
    Field(usize),
    StdField(StdField),
    /// An element of an array, any of them: two indexes may name the same one.
    Element,
}

/// A place whose object stays while it is assigned, of the type `ty`, and the parts of it whose
/// objects stay as well.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Storage {
    pub ty: Type,
    pub parts: Vec<(StorageStep, Storage)>,
}

impl Storage {
    const fn of(ty: Type) -> Self {
        Self {
            ty,
            parts: Vec::new(),
        }
    }

    fn part(&self, step: StorageStep) -> Option<&Self> {
        self.parts
            .iter()
            .find_map(|(held, part)| (*held == step).then_some(part))
    }

    fn at(&self, steps: &[StorageStep]) -> Option<&Self> {
        match steps {
            [] => Some(self),
            [step, rest @ ..] => self.part(*step)?.at(rest),
        }
    }

    /// Keeps the part of the place at `steps` as well, each with its type.
    fn keep(&mut self, steps: &[(StorageStep, Type)]) {
        let [(step, ty), rest @ ..] = steps else {
            return;
        };
        if let Some((_, part)) = self.parts.iter_mut().find(|(held, _)| held == step) {
            part.keep(rest);
            return;
        }
        let mut part = Self::of(ty.clone());
        part.keep(rest);
        self.parts.push((*step, part));
    }
}

/// A place in a variable's own storage, reached through no dereference, each step with the type
/// of what it reaches.
struct StoredPlace {
    local: LocalId,
    ty: Type,
    steps: Vec<(StorageStep, Type)>,
}

impl StoredPlace {
    /// Whether the place is `other` or holds it.
    fn holds(&self, other: &Self) -> bool {
        self.local == other.local
            && self.steps.len() <= other.steps.len()
            && self
                .steps
                .iter()
                .zip(&other.steps)
                .all(|((left, _), (right, _))| left == right)
    }
}

/// The place `place` names in a variable's own storage, where it is one.
fn stored_place(place: &Expression) -> Option<StoredPlace> {
    let (base, step) = match &place.kind {
        ExpressionKind::Local(local) => {
            return Some(StoredPlace {
                local: *local,
                ty: place.ty.clone(),
                steps: Vec::new(),
            });
        }
        ExpressionKind::Copy { operand, .. } => return stored_place(operand),
        ExpressionKind::Field { base, field, .. } => (base, StorageStep::Field(*field)),
        ExpressionKind::TupleField { base, index } => (base, StorageStep::Field(*index)),
        ExpressionKind::StdField { base, field } => (base, StorageStep::StdField(*field)),
        ExpressionKind::Index { base, .. } if matches!(base.ty, Type::Array { .. }) => {
            (base, StorageStep::Element)
        }
        _ => return None,
    };
    let mut stored = stored_place(base)?;
    stored.steps.push((step, place.ty.clone()));
    Some(stored)
}

/// What of the place `target` stays while it is assigned.
pub fn stored_at<'locals>(
    locals: &'locals [Local],
    target: &Expression,
) -> Option<&'locals Storage> {
    let stored = stored_place(target)?;
    let steps: Vec<StorageStep> = stored.steps.iter().map(|(step, _)| *step).collect();
    locals
        .get(stored.local.0)?
        .usage
        .storage
        .as_deref()?
        .at(&steps)
}

/// Finds what of `locals` raw pointers that the code `value` makes point at while that code
/// assigns it, says so of each, and makes every value moved out of such a place relocated.
pub fn keep_storage(value: &mut Expression, locals: &mut [Local]) {
    let mut pointed = Vec::new();
    let mut assigned = Vec::new();
    visit_expression(value, &mut |expression| match &expression.kind {
        ExpressionKind::Coerce {
            kind: CoercionKind::ReferencePointer { .. },
            operand,
        } => {
            if let ExpressionKind::Borrow { place, .. } = &operand.kind {
                pointed.extend(stored_place(place));
            }
        }
        ExpressionKind::Assign { target, .. } => assigned.extend(stored_place(target)),
        _ => {}
    });
    let mut kept = false;
    for place in pointed {
        if !assigned.iter().any(|target| target.holds(&place)) {
            continue;
        }
        let Some(local) = locals.get_mut(place.local.0) else {
            continue;
        };
        kept = true;
        local
            .usage
            .storage
            .get_or_insert_with(|| Box::new(Storage::of(place.ty)))
            .keep(&place.steps);
    }
    if kept {
        relocate(value, locals);
    }
}

/// Relocates what `value`, read as a value, moves out of the kept places of `locals`.
fn relocate(value: &mut Expression, locals: &[Local]) {
    if let Some(storage) = moved(value, locals) {
        let (ty, span) = (value.ty.clone(), value.span);
        let storage = Box::new(storage.clone());
        let operand = std::mem::replace(
            value,
            Expression {
                kind: ExpressionKind::Literal(Literal::Unit),
                ty: ty.clone(),
                span,
            },
        );
        *value = Expression {
            kind: ExpressionKind::Coerce {
                kind: CoercionKind::Relocated(storage),
                operand: Box::new(operand),
            },
            ty,
            span,
        };
        return;
    }
    match &mut value.kind {
        ExpressionKind::Borrow { place, .. } => within_place(place, locals),
        ExpressionKind::Assign { target, value }
        | ExpressionKind::AssignOp { target, value, .. } => {
            within_place(target, locals);
            relocate(value, locals);
        }
        ExpressionKind::Local(_)
        | ExpressionKind::Copy { .. }
        | ExpressionKind::Field { .. }
        | ExpressionKind::TupleField { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::Index { .. }
        | ExpressionKind::Deref(_) => within_place(value, locals),
        ExpressionKind::CallValue {
            callee,
            arguments,
            receiver,
            ..
        } => {
            match receiver {
                CallReceiver::Borrowed => within_place(callee, locals),
                CallReceiver::Consumed => relocate(callee, locals),
            }
            for argument in arguments {
                relocate(argument, locals);
            }
        }
        ExpressionKind::Closure {
            body,
            captures,
            lent,
            ..
        } => {
            for capture in captures {
                relocate(&mut capture.value, locals);
            }
            for capture in lent {
                within_place(&mut capture.value, locals);
            }
            relocate(body, locals);
        }
        ExpressionKind::Let { scrutinee, pattern } => {
            matched(scrutinee, [pattern], locals);
        }
        ExpressionKind::Match { scrutinee, arms } => {
            matched(
                scrutinee,
                arms.iter_mut().map(|arm| &mut arm.pattern),
                locals,
            );
            for arm in arms {
                if let Some(guard) = &mut arm.guard {
                    relocate(guard, locals);
                }
                relocate(&mut arm.body, locals);
            }
        }
        ExpressionKind::Block(block) => relocate_block(block, locals),
        _ => children(value, &mut |child| relocate(child, locals)),
    }
}

fn relocate_block(block: &mut Block, locals: &[Local]) {
    for statement in &mut block.statements {
        match statement {
            Statement::Expression(value) => relocate(value, locals),
            Statement::Let {
                pattern,
                initializer,
                otherwise,
            } => {
                match (pattern, initializer) {
                    (
                        Pattern::Binding {
                            read: BindingRead::Move,
                            ..
                        },
                        Some(initializer),
                    ) => relocate(initializer, locals),
                    (pattern, Some(initializer)) => matched(initializer, [pattern], locals),
                    (_, None) => {}
                }
                if let Some(otherwise) = otherwise {
                    relocate_block(otherwise, locals);
                }
            }
        }
    }
    if let Some(tail) = &mut block.tail {
        relocate(tail, locals);
    }
}

/// A place read without being moved: only what it is computed from is read as a value.
fn within_place(place: &mut Expression, locals: &[Local]) {
    match &mut place.kind {
        ExpressionKind::Local(_) => {}
        ExpressionKind::Copy { operand: base, .. }
        | ExpressionKind::Field { base, .. }
        | ExpressionKind::TupleField { base, .. }
        | ExpressionKind::StdField { base, .. }
        | ExpressionKind::Deref(base) => within_place(base, locals),
        ExpressionKind::Index { base, index, .. } => {
            within_place(base, locals);
            relocate(index, locals);
        }
        _ => relocate(place, locals),
    }
}

/// What patterns move out of the place `scrutinee` relocates as they bind it, and what is no
/// place is read as a value.
fn matched<'pattern>(
    scrutinee: &mut Expression,
    patterns: impl IntoIterator<Item = &'pattern mut Pattern>,
    locals: &[Local],
) {
    if let Some(storage) = stored_at(locals, scoped_value(scrutinee)) {
        for pattern in patterns {
            bind(pattern, storage);
        }
    }
    within_scopes(scrutinee, locals);
}

/// What `scrutinee`'s scopes hold, a place left where it is.
fn within_scopes(scrutinee: &mut Expression, locals: &[Local]) {
    if let ExpressionKind::Scope { value, .. } = &mut scrutinee.kind {
        within_scopes(value, locals);
        return;
    }
    within_place(scrutinee, locals);
}

/// What of the place it names `value`, read as a value, moves out, where that place is kept.
fn moved<'locals>(value: &Expression, locals: &'locals [Local]) -> Option<&'locals Storage> {
    match &value.kind {
        ExpressionKind::Copy { .. } => None,
        // What a box holds moves out of where the box is kept.
        ExpressionKind::Deref(boxed) if matches!(boxed.ty, Type::Std(StdType::Box, _)) => {
            moved(boxed, locals)
        }
        _ => stored_at(locals, value),
    }
}

/// Relocates what `pattern` moves out of a place `storage` is kept of.
fn bind(pattern: &mut Pattern, storage: &Storage) {
    let part = |pattern: &mut Pattern, step: StorageStep| {
        if let Some(part) = storage.part(step) {
            bind(pattern, part);
        }
    };
    match pattern {
        Pattern::Binding { read, .. } => relocate_binding(read, storage),
        Pattern::BindingAt { read, pattern, .. } => {
            relocate_binding(read, storage);
            bind(pattern, storage);
        }
        Pattern::Or { alternatives, .. } => {
            for alternative in alternatives {
                bind(alternative, storage);
            }
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } => {
            for (index, field) in fields {
                part(field, StorageStep::Field(*index));
            }
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            kind: SliceKind::Array { .. },
        } => {
            for element in prefix.iter_mut().chain(suffix) {
                part(element, StorageStep::Element);
            }
            if let Some(rest) = rest
                && storage.part(StorageStep::Element).is_some()
            {
                bind(&mut rest.pattern, storage);
            }
        }
        // A standard type's payload is no field a raw pointer names, and what a reference refers
        // to is not in the variable.
        Pattern::StdAdt { .. }
        | Pattern::Slice {
            kind: SliceKind::Slice,
            ..
        }
        | Pattern::Deref { .. }
        | Pattern::DerefCall { .. }
        | Pattern::Wildcard
        | Pattern::Never
        | Pattern::Literal { .. }
        | Pattern::Range { .. } => {}
    }
}

fn relocate_binding(read: &mut BindingRead, storage: &Storage) {
    if matches!(read, BindingRead::Move) {
        *read = BindingRead::Relocated(Box::new(storage.clone()));
    }
}
