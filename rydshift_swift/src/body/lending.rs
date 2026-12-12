//! Whether a passed mutable-reference parameter can be used as its Swift `inout` place directly.

use std::collections::BTreeSet;

use rydshift_ir::body::{Body, Statement};
use rydshift_ir::call::{CallItem, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::Type;
use rydshift_ir::walk::visit_expression_shallow;

use crate::SwiftCodegen;
use crate::items::inout::{member_place, passed_directly, requirement_place};

struct LendingScan {
    uses: Vec<usize>,
    dereferences: Vec<usize>,
    borrows: Vec<usize>,
    forwarded: Vec<usize>,
    // What a closure names, an async body's included, it captures, which no `inout` place can be.
    captured: Vec<bool>,
    // `(alias_local, borrowed_root)` pairs from `let alias = &mut root` statements.
    aliases: Vec<(LocalId, LocalId)>,
}

impl LendingScan {
    fn new(locals: usize) -> Self {
        LendingScan {
            uses: vec![0; locals],
            dereferences: vec![0; locals],
            borrows: vec![0; locals],
            forwarded: vec![0; locals],
            captured: vec![false; locals],
            aliases: Vec::new(),
        }
    }

    fn bump(counts: &mut [usize], local: LocalId) {
        if let Some(slot) = counts.get_mut(local.0) {
            *slot = slot.saturating_add(1);
        }
    }

    fn mark_captured(&mut self, local: LocalId) {
        if let Some(slot) = self.captured.get_mut(local.0) {
            *slot = true;
        }
    }

    fn visit(&mut self, module: &SwiftCodegen<'_>, expression: &Expression, in_closure: bool) {
        visit_expression_shallow(expression, &mut |expr| {
            if let ExpressionKind::Closure {
                body,
                captures,
                lent,
                ..
            } = &expr.kind
            {
                for capture in captures.iter().chain(lent.iter()) {
                    self.mark_captured(capture.local);
                }
                self.visit(module, body, true);
            }
            if let ExpressionKind::Local(local) = &expr.kind {
                if in_closure {
                    self.mark_captured(*local);
                }
                Self::bump(&mut self.uses, *local);
            }
            if let ExpressionKind::Deref(inner) = &expr.kind
                && let Some(local) = copied_local(inner)
            {
                Self::bump(&mut self.dereferences, local);
            }
            if let ExpressionKind::Borrow {
                mutable: true,
                place,
            } = &expr.kind
                && let Some(local) = borrowed_root(place)
            {
                Self::bump(&mut self.borrows, local);
            }
            if let ExpressionKind::Call { call, arguments } = &expr.kind {
                for (position, argument) in arguments.iter().enumerate() {
                    if !call_passes(module, &call.item, position) {
                        continue;
                    }
                    if let Some(local) = borrowed_local(argument) {
                        Self::bump(&mut self.forwarded, local);
                        if borrowed_binding(argument) == Some(local) {
                            Self::bump(&mut self.dereferences, local);
                        }
                    } else if matches!(argument.ty, Type::Reference { mutable: true, .. })
                        && let Some(local) = copied_local(argument)
                    {
                        Self::bump(&mut self.dereferences, local);
                    }
                }
            }
            if let ExpressionKind::Block(block) = &expr.kind {
                for statement in &block.statements {
                    if let Statement::Let {
                        pattern: Pattern::Binding { local, .. },
                        initializer: Some(initializer),
                        ..
                    } = statement
                        && let Some(root) = borrowed_local(initializer)
                    {
                        self.aliases.push((*local, root));
                    }
                }
            }
        });
    }
}

/// Parameters used only through a dereference can name their `inout` place directly.
pub(super) fn clean_parameters(module: &SwiftCodegen<'_>, body: &Body) -> BTreeSet<LocalId> {
    let mut scan = LendingScan::new(body.locals.len());
    scan.visit(module, &body.value, false);
    let direct_reference = |local: LocalId| {
        body.local(local).is_some_and(|declared| {
            matches!(&declared.ty, Type::Reference { mutable: true, pointee }
                if passed_directly(pointee))
        })
    };
    let is_captured = |local: LocalId| scan.captured.get(local.0).copied().unwrap_or(false);
    let count_of = |counts: &[usize], local: LocalId| counts.get(local.0).copied().unwrap_or(0);
    let aliases = std::mem::take(&mut scan.aliases);
    for (local, root) in aliases {
        let alias_candidate = !is_captured(local)
            && (direct_reference(local)
                || count_of(&scan.uses, local) == count_of(&scan.dereferences, local));
        if alias_candidate {
            LendingScan::bump(&mut scan.forwarded, root);
        }
    }
    body.locals
        .iter()
        .enumerate()
        .map(|(position, _)| LocalId(position))
        .filter(|&local| {
            !is_captured(local)
                && (direct_reference(local)
                    || count_of(&scan.uses, local) == count_of(&scan.dereferences, local))
                && count_of(&scan.borrows, local) == count_of(&scan.forwarded, local)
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
        | ExpressionKind::Computed { .. }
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
