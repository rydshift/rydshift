//! Which callable an expression is, where the body it is in says so: what generic code calls with
//! values that have no place is refused only where that callable reads one.

use crate::body::{Body, Statement};
use crate::call::CallItem;
use crate::expression::{Expression, ExpressionKind};
use crate::item::Param;
use crate::pattern::Pattern;
use crate::symbol::{LocalId, SymbolId};
use crate::types::Type;
use crate::walk_ref::visit_expression;

/// A callable a body names.
#[derive(Clone, Copy, Debug)]
pub enum Callable<'ir> {
    /// A closure, by its parameters.
    Closure(&'ir [Param]),
    /// A function of the crate's or of one it links.
    Function(SymbolId),
}

/// The callable `expression` is or borrows in `body`. None where another body made it, as one a
/// parameter or a field holds.
pub fn named_callable<'ir>(body: &'ir Body, expression: &'ir Expression) -> Option<Callable<'ir>> {
    match &expression.unscoped().kind {
        ExpressionKind::Closure { params, .. } => Some(Callable::Closure(params)),
        ExpressionKind::Function(call) => match call.item {
            CallItem::Function(symbol) => Some(Callable::Function(symbol)),
            CallItem::Std(_) | CallItem::Host(_) | CallItem::TraitMethod { .. } => None,
        },
        ExpressionKind::Borrow { place, .. } => named_callable(body, place),
        ExpressionKind::Coerce { operand, .. }
        | ExpressionKind::Copy { operand, .. }
        | ExpressionKind::Deref(operand)
        | ExpressionKind::Temporary { value: operand, .. } => named_callable(body, operand),
        ExpressionKind::Local(local) => named_callable(body, bound_to(body, *local)?),
        _ => None,
    }
}

/// Whether a call of generic code that gives `output` and is handed `arguments` may hand back a
/// reference to `pointee` that is nested in one: in what it gives, or in what one lends to change.
pub fn carried_back(pointee: &Type, output: &Type, arguments: &[Expression]) -> bool {
    let mut carried = Vec::new();
    output.shared_pointees(&mut carried);
    let mut changed = Vec::new();
    for argument in arguments {
        argument.ty.mutable_pointees(&mut changed);
    }
    for changed in &changed {
        changed.shared_pointees(&mut carried);
    }
    carried.contains(pointee)
}

/// What the `let` that binds `local` alone gives it. Whatever a variable of a closure is assigned
/// is the same closure, whose type no other has.
fn bound_to(body: &Body, local: LocalId) -> Option<&Expression> {
    let mut found = None;
    visit_expression(&body.value, &mut |expression| {
        let ExpressionKind::Block(block) = &expression.kind else {
            return;
        };
        for statement in &block.statements {
            if let Statement::Let {
                pattern: Pattern::Binding { local: bound, .. },
                initializer: Some(value),
                ..
            } = statement
                && *bound == local
            {
                found = Some(value.as_ref());
            }
        }
    });
    found
}
