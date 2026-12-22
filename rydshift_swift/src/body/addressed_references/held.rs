//! Which expressions of an addressed reference are its `MutRef` where they are stored, and the
//! operands handed in that form.

use rydshift_ir::call::CallItem;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::Param;
use rydshift_ir::places::Keeping;
use rydshift_ir::symbol::LocalId;

use super::super::Lowering;
use super::super::references::without_copy;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// Whether `local` holds an addressed reference's `MutRef`: one of a value held by value
    /// unless it holds the value, and one of a slice where it keeps the `MutSlice`.
    pub(crate) fn holds_addressed_local(&self, local: LocalId) -> bool {
        let held = self
            .body
            .local(local)
            .is_some_and(|declared| self.module.held_reference(&declared.ty));
        if held {
            !self.valued.contains(&local)
        } else {
            self.kept_references.borrow().holds(local)
        }
    }

    /// `local`, of an addressed reference, holds the value it refers to, which has no place the
    /// back end names: one a pattern binds by reference, or a parameter the standard library
    /// hands the value.
    pub(crate) fn value_local(&mut self, local: LocalId) {
        self.valued.insert(local);
    }

    /// The name of the constant the body reads the parameter `local`, taken as `name`, as from here.
    pub(crate) fn read_as(&mut self, local: LocalId, name: &str) -> String {
        let read = self.fresh(name);
        self.locals.insert(local, read.clone());
        read
    }

    /// The view of the slice whose place `name`, the parameter `local` is, holds, which the body
    /// reads the parameter as.
    pub(crate) fn viewed_param(&mut self, local: LocalId, name: &str) -> Option<Statement> {
        let view = self.read_as(local, name);
        Some(Statement::Let {
            name: view,
            ty: None,
            value: Some(
                Runtime::MutSlice
                    .value()
                    .call_labelled("slice", SwiftExpression::name(name)),
            ),
        })
    }

    /// `local`, a parameter of a closure lowered again, is handed as its `MutRef` this time.
    pub(crate) fn refer_local(&mut self, local: LocalId) {
        self.valued.remove(&local);
    }

    /// Whether `expression`, an addressed reference, is the `MutRef` where it is stored.
    pub(crate) fn holds_addressed(&self, expression: &Expression) -> bool {
        if !self.module.addressed_reference(&expression.ty) {
            return false;
        }
        let inner = without_copy(expression);
        if !self.module.held_reference(&inner.ty) {
            return match &inner.kind {
                ExpressionKind::Local(local) => self.holds_addressed_local(*local),
                ExpressionKind::Call { call, .. } => match &call.item {
                    CallItem::Function(symbol) => self.gives_addressed(*symbol),
                    CallItem::Std(_) | CallItem::Host(_) | CallItem::TraitMethod { .. } => false,
                },
                _ => false,
            };
        }
        match &inner.kind {
            ExpressionKind::Local(local) => self.holds_addressed_local(*local),
            ExpressionKind::Scope { value, .. } | ExpressionKind::Temporary { value, .. } => {
                self.holds_addressed(value)
            }
            ExpressionKind::Call { call, arguments } => {
                self.gives_ref(call, arguments, &inner.ty, inner.span)
            }
            // A place is held where it lies, what a callable gives is as its signature writes it,
            // and a block's value is put in a variable of its type.
            ExpressionKind::Index { .. }
            | ExpressionKind::Field { .. }
            | ExpressionKind::TupleField { .. }
            | ExpressionKind::StdField { .. }
            | ExpressionKind::Deref(_)
            | ExpressionKind::Try { .. }
            | ExpressionKind::CallValue { .. }
            | ExpressionKind::Static(_)
            | ExpressionKind::Constant { .. }
            | ExpressionKind::Block(_)
            | ExpressionKind::If { .. }
            | ExpressionKind::Match { .. }
            | ExpressionKind::Labelled { .. }
            | ExpressionKind::Loop { .. } => true,
            _ => false,
        }
    }

    /// `called` is the tuple an impl of a function trait is called with: each reference it holds,
    /// and each its pattern binds, may have no place.
    pub(crate) fn call_with(&mut self, called: Option<&Param>) {
        self.called_with = called.map(|called| called.local);
        if let Some(pattern) = called.and_then(|called| called.pattern.as_ref()) {
            for (local, _) in pattern.bound_locals() {
                self.taint_addressed(local);
            }
        }
    }

    /// `lower`, with each of `kept` handed as an addressed reference's `MutRef`; those it did not
    /// read are forgotten after it.
    pub(crate) fn keeping<Made>(
        &mut self,
        kept: Vec<&'ir Expression>,
        lower: impl FnOnce(&mut Self) -> Made,
    ) -> Made {
        self.kept_operands.extend(kept.iter().copied());
        let made = lower(self);
        self.kept_operands
            .retain(|operand| !kept.iter().any(|ours| std::ptr::eq(*operand, *ours)));
        made
    }

    /// `lower`, with the references `operands` are or borrow unread, as a witness that takes
    /// values formats or calls them.
    pub(crate) fn unread_in<Made>(
        &mut self,
        operands: &[Expression],
        lower: impl FnOnce(&mut Self) -> Made,
    ) -> Made {
        let before = self.unread.len();
        let mut reached: Vec<&Expression> = operands.iter().collect();
        while let Some(operand) = reached.pop() {
            let operand = without_copy(operand.unscoped());
            if self.module.held_reference(&operand.ty) {
                self.unread.push(operand.span);
            }
            match &operand.kind {
                ExpressionKind::Borrow { place, .. } => reached.push(place),
                ExpressionKind::Coerce { operand, .. }
                | ExpressionKind::Deref(operand)
                | ExpressionKind::Temporary { value: operand, .. } => reached.push(operand),
                ExpressionKind::Tuple(parts) => reached.extend(parts),
                _ => {}
            }
        }
        let made = lower(self);
        self.unread.truncate(before);
        made
    }

    /// Hands each of `parts` that is an addressed reference held as its `MutRef` in that form,
    /// as a construction stores it.
    pub(crate) fn keep_held(&mut self, parts: impl Iterator<Item = &'ir Expression>) {
        for part in parts {
            if self.module.held_reference(&part.ty) {
                self.kept_operands.push(part);
            }
        }
    }

    /// `expression` as a construction stores it: an addressed reference as its `MutRef`, and
    /// anything else as its value.
    pub(crate) fn held_operand(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if self.module.held_reference(&expression.ty) {
            self.addressed(expression, Keeping::Elsewhere, out)
        } else {
            self.value(expression, out)
        }
    }
}
