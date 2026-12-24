//! Whether code may read the address of what a reference local refers to: a pointer or a trait
//! object is made through it or through a local given it, it is handed to a callable of the
//! program's, or to a standard trait's method of a generic type, which an impl of the program's may
//! answer, or it is borrowed itself, as formatting borrows what `{:p}` writes. What only reads the
//! value through it, or hands it to the standard library's own code, reads none.

use std::collections::BTreeSet;

use crate::body::Statement;
use crate::call::{CallItem, TraitMethodId};
use crate::coercion::CoercionKind;
use crate::expression::{Expression, ExpressionKind};
use crate::pattern::Pattern;
use crate::symbol::LocalId;
use crate::walk_ref::visit_expression;

use super::roots::{PlaceRoot, place_root, reborrowed, referring_local, scoped_value, uncopied};

/// Whether `value` may read the address of what the reference `local` refers to.
pub fn reads_place_of(value: &Expression, local: LocalId) -> bool {
    let holders = holders_of(value, local);
    let holds = |reference: &Expression| {
        reached_local(reference).is_some_and(|reached| holders.contains(&reached))
    };
    let mut read = false;
    visit_expression(value, &mut |expression| {
        if read {
            return;
        }
        read = reads_through(expression, &holds, &holders);
    });
    read
}

/// Whether `expression` itself may read the address of what a reference `holds` says is one of
/// `holders` refers to.
fn reads_through(
    expression: &Expression,
    holds: &dyn Fn(&Expression) -> bool,
    holders: &BTreeSet<LocalId>,
) -> bool {
    if let ExpressionKind::Coerce {
        kind: CoercionKind::ReferencePointer { .. } | CoercionKind::TraitObject { .. },
        operand,
    } = &expression.kind
    {
        return holds(operand);
    }
    // A standard trait's method of a generic type may be answered by an impl of the program's.
    if let ExpressionKind::Call { call, arguments } = &expression.kind {
        let program = program_callable(&call.item);
        let traited = matches!(
            call.item,
            CallItem::TraitMethod {
                method: TraitMethodId::Std(_),
                ..
            }
        );
        return arguments.iter().any(|argument| {
            holds(argument) && (program || (traited && argument.ty.mentions_parameters()))
        });
    }
    if let ExpressionKind::CallValue { arguments, .. } = &expression.kind {
        return arguments.iter().any(holds);
    }
    if let ExpressionKind::Borrow { place, .. } = &expression.kind
        && let ExpressionKind::Local(borrowed) = &uncopied(place).kind
    {
        return holders.contains(borrowed);
    }
    false
}

/// `local` and each local a `let` gives what it refers to, as far as they chain.
fn holders_of(value: &Expression, local: LocalId) -> BTreeSet<LocalId> {
    let mut bound: Vec<(LocalId, LocalId)> = Vec::new();
    visit_expression(value, &mut |expression| {
        let ExpressionKind::Block(block) = &expression.kind else {
            return;
        };
        for statement in &block.statements {
            if let Statement::Let {
                pattern: Pattern::Binding { local: binding, .. },
                initializer: Some(initializer),
                ..
            } = statement
                && let Some(reached) = reached_local(scoped_value(initializer))
            {
                bound.push((reached, *binding));
            }
        }
    });
    let mut holders = BTreeSet::from([local]);
    let mut grown = true;
    while grown {
        grown = false;
        for (reached, binding) in &bound {
            if holders.contains(reached) {
                grown |= holders.insert(*binding);
            }
        }
    }
    holders
}

/// The reference local what `reference` refers to, or a part of it, is reached through.
fn reached_local(reference: &Expression) -> Option<LocalId> {
    let reference = reborrowed(reference);
    if let Some(local) = referring_local(reference) {
        return Some(local);
    }
    let ExpressionKind::Borrow { place, .. } = &reference.kind else {
        return None;
    };
    match place_root(place)? {
        (PlaceRoot::Referred(inner), _) => referring_local(inner),
        (PlaceRoot::Variable(_) | PlaceRoot::Element(_), _) => None,
    }
}

/// Whether `item` is a function or a trait's method of the program's, which may read an address.
fn program_callable(item: &CallItem) -> bool {
    match item {
        CallItem::Function(_)
        | CallItem::TraitMethod {
            method: TraitMethodId::User(_),
            ..
        } => true,
        CallItem::Std(_)
        | CallItem::Host(_)
        | CallItem::TraitMethod {
            method: TraitMethodId::Std(_),
            ..
        } => false,
    }
}

#[cfg(test)]
mod tests;
