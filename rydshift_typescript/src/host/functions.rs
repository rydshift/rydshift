//! What a worker's message can hold that names something of the program's: a function, and a
//! thread-local's key. Each module registers every function of the program it makes a value of,
//! and each thread-local it declares, under the key both sides of a worker know it by, before
//! anything of the module runs; a message carries that key. A worker loads every module of the crate that
//! registers one, as a function a message holds may sit in any struct it names, so the function
//! a key names is there to give back.

use std::path::PathBuf;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::Module;
use rydshift_ir::backend::Items;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::item::{ConstantKind, Item};
use rydshift_ir::references::{References, item_symbols};
use rydshift_ir::symbol::{CallerLocation, SymbolId};

use super::super::index::CrateIndex;
use super::super::paths::module_file;
use super::super::runtime::island::IslandMember;
use super::super::{CrateContext, TsCodegen};

/// The functions a walk of the IR finds made values, each a function value is the function
/// itself: one of no type parameters, handed no caller.
struct FunctionValues<'index, 'ir> {
    index: &'index CrateIndex<'ir>,
    found: Vec<SymbolId>,
}

impl References for FunctionValues<'_, '_> {
    fn symbol(&mut self, _symbol: SymbolId) {}

    fn function_value(&mut self, call: &Call) {
        let CallItem::Function(symbol) = call.item else {
            return;
        };
        let generic = self.index.function(symbol).is_none_or(|declaration| {
            !declaration.function.generics.params.is_empty()
                || declaration
                    .parent_generics
                    .is_some_and(|generics| !generics.params.is_empty())
        });
        if generic || call.caller == Some(CallerLocation::Handed) || self.found.contains(&symbol) {
            return;
        }
        self.found.push(symbol);
    }
}

/// The functions `module` makes values of, of the items `items` generates, which it registers.
fn function_values(index: &CrateIndex<'_>, items: &Items, module: &Module) -> Vec<SymbolId> {
    let mut values = FunctionValues {
        index,
        found: Vec::new(),
    };
    for item in &module.items {
        if items.includes(item.symbol()) {
            item_symbols(item, &mut values);
        }
    }
    values.found.sort();
    values.found
}

/// The thread-locals `module` declares, of the items `items` generates, which it registers.
fn thread_locals(items: &Items, module: &Module) -> Vec<SymbolId> {
    module
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Constant(constant)
                if matches!(constant.kind, ConstantKind::ThreadLocal(_))
                    && items.includes(constant.symbol) =>
            {
                Some(constant.symbol)
            }
            Item::Constant(_)
            | Item::Adt(_)
            | Item::TypeAlias(_)
            | Item::Function(_)
            | Item::Impl(_)
            | Item::Trait(_) => None,
        })
        .collect()
}

/// The key `symbol` is registered under, the same on every side.
fn key(symbol: SymbolId) -> String {
    format!("{}:{}", symbol.krate.0, symbol.index)
}

/// The files of the modules of the crate that register a function, which a worker whose messages
/// hold one loads.
pub(crate) fn registering_files(context: &CrateContext<'_>) -> Vec<PathBuf> {
    context
        .krate
        .modules
        .iter()
        .filter(|module| {
            !function_values(context.index, context.items, module).is_empty()
                || !thread_locals(context.items, module).is_empty()
        })
        .map(|module| module_file(context.krate, module))
        .collect()
}

impl<'a> TsCodegen<'_, 'a> {
    /// What registers each function the module makes a value of, and each thread-local it
    /// declares, under its key.
    pub(crate) fn value_registrations(&self) -> Vec<Statement<'a>> {
        let register = |symbol: SymbolId, value: JsExpression<'a>| {
            self.js.expr_stmt(self.js.call(
                self.island_member(IslandMember::RegisterValue),
                [self.js.string(&key(symbol)), value],
            ))
        };
        let functions = function_values(self.index, self.items, self.module)
            .into_iter()
            .filter_map(|symbol| {
                let span = self.krate.symbols.get(symbol)?.span;
                Some(register(symbol, self.symbol(symbol, span)))
            });
        let locals = thread_locals(self.items, self.module)
            .into_iter()
            .filter_map(|symbol| {
                let span = self.krate.symbols.get(symbol)?.span;
                Some(register(symbol, self.static_cell(symbol, span)))
            });
        functions.chain(locals).collect()
    }
}
