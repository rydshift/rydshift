//! Which locals of each function are assigned to, as themselves: what a Swift variable needs
//! where a constant is otherwise enough. A local of an object of the runtime's that changes in
//! place, which Rust declares `mut` to change through it, needs a variable only then.

use std::collections::{BTreeMap, BTreeSet};

use rydshift_ir::Crate;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::{Function, Item};
use rydshift_ir::symbol::{LocalId, SymbolId};
use rydshift_ir::walk::function_expressions;

/// The locals each function of `krate` assigns to as themselves, by the function.
pub(crate) fn assigned_locals(krate: &mut Crate) -> BTreeMap<SymbolId, BTreeSet<LocalId>> {
    let mut assigned = BTreeMap::new();
    for module in &mut krate.modules {
        for item in &mut module.items {
            let functions: Vec<&mut Function> = match item {
                Item::Function(function) => vec![function],
                Item::Impl(implementation) => implementation.functions.iter_mut().collect(),
                Item::Trait(trait_item) => trait_item
                    .methods
                    .iter_mut()
                    .filter_map(|method| method.default.as_mut())
                    .collect(),
                Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => Vec::new(),
            };
            for function in functions {
                let mut locals = BTreeSet::new();
                function_expressions(function, &mut |expression: &mut Expression| {
                    if let ExpressionKind::Assign { target, .. }
                    | ExpressionKind::AssignOp { target, .. } = &expression.kind
                        && let ExpressionKind::Local(local) = target.kind
                    {
                        locals.insert(local);
                    }
                });
                assigned.insert(function.symbol, locals);
            }
        }
    }
    assigned
}
