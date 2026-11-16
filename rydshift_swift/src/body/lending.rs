//! Whether a passed mutable-reference parameter can be used as its Swift `inout` place directly.

use std::collections::{BTreeMap, BTreeSet};

use rydshift_ir::body::{Body, Statement};
use rydshift_ir::call::{CallItem, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::items::inout::{member_place, passed_directly, requirement_place};

/// Parameters used only through a dereference can name their `inout` place directly.
pub(super) fn clean_parameters(module: &SwiftCodegen<'_>, body: &Body) -> BTreeSet<LocalId> {
    let mut value = body.value.clone();
    let mut uses = BTreeMap::<LocalId, usize>::new();
    let mut dereferences = BTreeMap::<LocalId, usize>::new();
    let mut borrows = BTreeMap::<LocalId, usize>::new();
    let mut forwarded = BTreeMap::<LocalId, usize>::new();
    // What a closure names, an async body's included, it captures, which no `inout` place can be.
    let mut captured = BTreeSet::<LocalId>::new();
    rydshift_ir::walk::expression_tree(&mut value, &mut |expression| {
        if let ExpressionKind::Closure {
            body,
            captures,
            lent,
            ..
        } = &mut expression.kind
        {
            captured.extend(
                captures
                    .iter()
                    .chain(lent.iter())
                    .map(|capture| capture.local),
            );
            rydshift_ir::walk::expression_tree(body, &mut |inner| {
                if let ExpressionKind::Local(local) = &inner.kind {
                    captured.insert(*local);
                }
            });
        }
        if let ExpressionKind::Local(local) = &expression.kind {
            let count = uses.entry(*local).or_default();
            *count = count.saturating_add(1);
        }
        if let ExpressionKind::Deref(inner) = &expression.kind
            && let Some(local) = copied_local(inner)
        {
            let count = dereferences.entry(local).or_default();
            *count = count.saturating_add(1);
        }
        if let ExpressionKind::Borrow {
            mutable: true,
            place,
        } = &expression.kind
            && let Some(local) = borrowed_root(place)
        {
            let count = borrows.entry(local).or_default();
            *count = count.saturating_add(1);
        }
        if let ExpressionKind::Call { call, arguments } = &expression.kind {
            for (position, argument) in arguments.iter().enumerate() {
                if call_passes(module, &call.item, position)
                    && let Some(local) = borrowed_local(argument)
                {
                    let count = forwarded.entry(local).or_default();
                    *count = count.saturating_add(1);
                    if borrowed_binding(argument) == Some(local) {
                        let count = dereferences.entry(local).or_default();
                        *count = count.saturating_add(1);
                    }
                } else if call_passes(module, &call.item, position)
                    && matches!(argument.ty, Type::Reference { mutable: true, .. })
                    && let Some(local) = copied_local(argument)
                {
                    let count = dereferences.entry(local).or_default();
                    *count = count.saturating_add(1);
                }
            }
        }
    });
    let direct_reference = |local: &LocalId| {
        body.local(*local).is_some_and(|declared| {
            matches!(&declared.ty, Type::Reference { mutable: true, pointee }
                if passed_directly(pointee))
        })
    };
    let alias_candidate = |local: &LocalId| {
        !captured.contains(local)
            && (direct_reference(local)
                || uses
                    .get(local)
                    .is_none_or(|count| dereferences.get(local) == Some(count)))
    };
    let mut aliases = body.value.clone();
    rydshift_ir::walk::expression_tree(&mut aliases, &mut |expression| {
        let ExpressionKind::Block(block) = &expression.kind else {
            return;
        };
        for statement in &block.statements {
            let Statement::Let {
                pattern: Pattern::Binding { local, .. },
                initializer: Some(initializer),
                ..
            } = statement
            else {
                continue;
            };
            if alias_candidate(local)
                && let Some(root) = borrowed_local(initializer)
            {
                let count = forwarded.entry(root).or_default();
                *count = count.saturating_add(1);
            }
        }
    });
    body.locals
        .iter()
        .enumerate()
        .map(|(position, _)| LocalId(position))
        .filter(|local| {
            !captured.contains(local)
                && (direct_reference(local)
                    || uses
                        .get(local)
                        .is_none_or(|count| dereferences.get(local) == Some(count)))
                && borrows
                    .get(local)
                    .is_none_or(|count| forwarded.get(local) == Some(count))
        })
        .collect()
}

fn call_passes(module: &SwiftCodegen<'_>, item: &CallItem, position: usize) -> bool {
    match item {
        CallItem::Function(symbol) => {
            module
                .context
                .index
                .function(*symbol)
                .is_some_and(|(_, function)| {
                    member_place(module.context, function, position).is_some()
                })
        }
        CallItem::TraitMethod {
            method: TraitMethodId::User(symbol),
            ..
        } => module
            .context
            .index
            .trait_method(*symbol)
            .is_some_and(|method| requirement_place(method, position).is_some()),
        CallItem::Std(StdItem::Mem(MemFunction::Swap)) => position < 2,
        CallItem::Std(StdItem::Mem(MemFunction::Replace | MemFunction::Take)) => position == 0,
        CallItem::Std(_)
        | CallItem::TraitMethod {
            method: TraitMethodId::Std(_),
            ..
        }
        | CallItem::Host(_) => false,
    }
}

fn borrowed_local(expression: &Expression) -> Option<LocalId> {
    if let ExpressionKind::Scope { value, .. } = &expression.kind {
        return borrowed_local(value);
    }
    let ExpressionKind::Borrow {
        mutable: true,
        place,
    } = &expression.kind
    else {
        return None;
    };
    borrowed_root(place)
}

/// A local reference binding borrowed as a place itself, as in `&mut p`.
fn borrowed_binding(expression: &Expression) -> Option<LocalId> {
    if let ExpressionKind::Scope { value, .. } = &expression.kind {
        return borrowed_binding(value);
    }
    let ExpressionKind::Borrow {
        mutable: true,
        place,
    } = &expression.kind
    else {
        return None;
    };
    copied_local(place)
}

fn borrowed_root(place: &Expression) -> Option<LocalId> {
    copied_local(place).or_else(|| referent_root(place))
}

/// The local whose referent `place` is in: `*p`, or a field, an element or a further referent of
/// it. A `&mut` of any such place the body does not hand straight to an `inout` is a reference
/// that holds the parameter, which no `inout` place can be.
fn referent_root(place: &Expression) -> Option<LocalId> {
    if let ExpressionKind::Scope { value, .. } = &place.kind {
        return referent_root(value);
    }
    match place.place_step()? {
        PlaceStep::Deref(inner) => copied_local(inner).or_else(|| referent_root(inner)),
        PlaceStep::Field(base)
        | PlaceStep::StdField(base)
        | PlaceStep::Index { base, .. }
        | PlaceStep::Copy(base) => referent_root(base),
        PlaceStep::Local(_) => None,
    }
}

fn copied_local(expression: &Expression) -> Option<LocalId> {
    match &expression.kind {
        ExpressionKind::Local(local) => Some(*local),
        ExpressionKind::Copy { operand, .. } | ExpressionKind::Scope { value: operand, .. } => {
            copied_local(operand)
        }
        ExpressionKind::Literal(_)
        | ExpressionKind::Item(_)
        | ExpressionKind::Static(_)
        | ExpressionKind::StaticMut(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Unary { .. }
        | ExpressionKind::Cast(_)
        | ExpressionKind::Coerce { .. }
        | ExpressionKind::Binary { .. }
        | ExpressionKind::Logical { .. }
        | ExpressionKind::Let { .. }
        | ExpressionKind::Call { .. }
        | ExpressionKind::CallValue { .. }
        | ExpressionKind::Closure { .. }
        | ExpressionKind::Yield(_)
        | ExpressionKind::Try { .. }
        | ExpressionKind::Temporary { .. }
        | ExpressionKind::If { .. }
        | ExpressionKind::Match { .. }
        | ExpressionKind::For { .. }
        | ExpressionKind::Loop { .. }
        | ExpressionKind::Labelled { .. }
        | ExpressionKind::Break { .. }
        | ExpressionKind::Continue { .. }
        | ExpressionKind::Block(_)
        | ExpressionKind::Assign { .. }
        | ExpressionKind::AssignOp { .. }
        | ExpressionKind::Return(_)
        | ExpressionKind::Borrow { .. }
        | ExpressionKind::Deref(_)
        | ExpressionKind::Tuple(_)
        | ExpressionKind::Array(_)
        | ExpressionKind::Repeat { .. }
        | ExpressionKind::Adt { .. }
        | ExpressionKind::StdAdt { .. }
        | ExpressionKind::Range { .. }
        | ExpressionKind::Index { .. }
        | ExpressionKind::TupleField { .. }
        | ExpressionKind::Field { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::FormatArguments { .. }
        | ExpressionKind::IntegerCrossing { .. } => None,
    }
}
