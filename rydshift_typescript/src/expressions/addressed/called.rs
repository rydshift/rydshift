//! What callables are called with: a reference of no place is refused by the callable that reads
//! its place, not where it is handed on.

use rydshift_ir::call::{CallItem, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::{Code, Item, Param};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SymbolId;

use super::super::super::TsCodegen;
use super::super::access::without_copy;

impl TsCodegen<'_, '_> {
    /// `compile`, which compiles what a callable is called with, `arguments`, each and what it is
    /// made of: a callable refuses what it is handed of no place where it reads that.
    pub(crate) fn calling_with<Made>(
        &self,
        arguments: &[&Expression],
        compile: impl FnOnce() -> Made,
    ) -> Made {
        let before = self.called.borrow().len();
        let mut reached = arguments.to_vec();
        while let Some(argument) = reached.pop() {
            let argument = without_copy(argument.unscoped());
            self.called.borrow_mut().push(argument.span);
            match &argument.kind {
                ExpressionKind::Borrow { place, .. } => reached.push(place),
                ExpressionKind::Coerce { operand, .. }
                | ExpressionKind::Deref(operand)
                | ExpressionKind::Temporary { value: operand, .. } => reached.push(operand),
                ExpressionKind::Tuple(parts) => reached.extend(parts),
                _ => {}
            }
        }
        let made = compile();
        self.called.borrow_mut().truncate(before);
        made
    }

    /// Whether the function `item` calls reads no place of what it is handed, or refuses what it
    /// reads one of itself: an island's that reads no address, which is handed copies, and a
    /// method of an impl of a function trait.
    pub(crate) fn reads_no_place(&self, item: &CallItem) -> bool {
        let CallItem::Function(function) = item else {
            return false;
        };
        self.called_through(*function)
            || self.index.function(*function).is_some_and(|callee| {
                matches!(&callee.function.code, Code::Island(island) if !island.reads_addresses())
            })
    }

    /// Whether `function` is a method of an impl of a function trait.
    pub(crate) fn called_through(&self, function: SymbolId) -> bool {
        matches!(
            self.index.item_of(function),
            Some(Item::Impl(implementation)) if implementation.trait_ref.as_ref().is_some_and(|trait_ref| {
                matches!(
                    trait_ref.trait_id,
                    TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
                )
            })
        )
    }

    /// `called` is the tuple an impl of a function trait is called with: each reference it holds,
    /// and each its pattern binds, may have no place.
    pub(crate) fn call_with(&self, called: Option<&Param>) {
        self.called_with.set(called.map(|called| called.local));
        if let Some(pattern) = called.and_then(|called| called.pattern.as_ref()) {
            for (local, _) in pattern.bound_locals() {
                self.taint_addressed(local);
            }
        }
    }
}
