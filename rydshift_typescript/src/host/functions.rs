//! What a worker's message can hold that names something of the program's: a function, a
//! thread-local's key, and the place a trait object was made at. Each module registers every function of the program it makes a value of,
//! and each thread-local it declares, under the key both sides of a worker know it by, before
//! anything of the module runs; a message carries that key. A worker loads every module of the crate that
//! registers one, as a function a message holds may sit in any struct it names, so the function
//! a key names is there to give back.

use std::path::PathBuf;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression as JsExpression, Program, SourceType, Statement};
use oxc_span::SPAN;
use rydshift_ir::Module;
use rydshift_ir::backend::{Items, OutputFile};
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::web::workers::WorkerFunction;
use rydshift_ir::item::{ConstantKind, Item};
use rydshift_ir::references::{References, item_symbols};
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::index::CrateIndex;
use super::super::paths::{
    linked_registrations_specifier, module_file, registrations_file, relative_specifier,
    styled_address,
};
use super::super::runtime::island::IslandMember;
use super::super::{CrateContext, TsCodegen};

/// The functions a walk of the IR finds made values, each a function value is the function
/// itself: one of no type parameters, handed no caller.
struct FunctionValues<'index, 'ir> {
    index: &'index CrateIndex<'ir>,
    /// The closures a worker's message may hold, by where each is written.
    crossing: &'ir [SpanId],
    found: Vec<SymbolId>,
    /// Whether a value is made a trait object a worker's message can copy, or a closure a
    /// function pointer the module hoists and registers.
    registers: bool,
    /// Whether the function the walk is in has no type parameters, its own or its impl's.
    plain_function: bool,
}

impl References for FunctionValues<'_, '_> {
    fn symbol(&mut self, _symbol: SymbolId) {}

    fn object_copied(&mut self) {
        self.registers = true;
    }

    fn standard_function_value(&mut self) {
        if self.plain_function {
            self.registers = true;
        }
    }

    fn function(&mut self, symbol: SymbolId) {
        self.plain_function = plain_function(self.index, symbol);
    }

    fn closure(&mut self, closure: &Expression) {
        if self.plain_function && self.crossing.contains(&closure.span) {
            self.registers = true;
        }
    }

    fn reified(&mut self, operand: &Expression, _pointer: &Type, _worker: Option<&WorkerFunction>) {
        if matches!(operand.kind, ExpressionKind::Closure { .. }) && self.plain_function {
            self.registers = true;
        }
    }

    fn function_value(&mut self, call: &Call) {
        let CallItem::Function(symbol) = call.item else {
            return;
        };
        // A function of type parameters, or one handed its caller, is made a function of its
        // own where code of none makes it a value, which the module hoists and registers.
        if !plain_function(self.index, symbol) || call.caller == Some(CallerLocation::Handed) {
            if self.plain_function {
                self.registers = true;
            }
            return;
        }
        if !self.found.contains(&symbol) {
            self.found.push(symbol);
        }
    }

    fn made_value(&mut self) {
        if self.plain_function {
            self.registers = true;
        }
    }
}

/// Whether `symbol` is a function of no type parameters, its own or its impl's or trait's.
pub(crate) fn plain_function(index: &CrateIndex<'_>, symbol: SymbolId) -> bool {
    index.function(symbol).is_some_and(|declaration| {
        declaration.function.generics.params.is_empty()
            && declaration
                .parent_generics
                .is_none_or(|generics| generics.params.is_empty())
    })
}

/// The functions `module` makes values of, of the items `items` generates, which it registers,
/// and whether it makes a trait object a worker's message can copy, or hoists a closure made a
/// function pointer, which it registers too.
fn function_values<'ir>(
    index: &CrateIndex<'ir>,
    crossing: &'ir [SpanId],
    items: &Items,
    module: &Module,
) -> (Vec<SymbolId>, bool) {
    let mut values = FunctionValues {
        index,
        crossing,
        found: Vec::new(),
        registers: false,
        plain_function: false,
    };
    for item in &module.items {
        if items.includes(item.symbol()) {
            // What is walked outside a function is never hoisted.
            values.plain_function = false;
            item_symbols(item, &mut values);
        }
    }
    values.found.sort();
    (values.found, values.registers)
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
            let (functions, objects) = function_values(
                context.index,
                &context.krate.crossing_closures,
                context.items,
                module,
            );
            objects || !functions.is_empty() || !thread_locals(context.items, module).is_empty()
        })
        .map(|module| module_file(context.krate, module))
        .collect()
}

/// The module that loads every module of the crate that registers something and the same module
/// of each crate it links, which a worker loads (`paths::registrations_file`).
pub(crate) fn registrations_module(context: &CrateContext<'_>) -> Option<OutputFile> {
    let krate = context.krate;
    let module = krate.modules.first()?;
    let file = registrations_file(krate);
    let allocator = Allocator::default();
    let codegen = TsCodegen::new(context, module, &allocator);
    let js = &codegen.js;
    let imports = context.program.imports;
    let mut statements: Vec<Statement<'_>> = registering_files(context)
        .iter()
        .map(|registering| {
            js.import_for_effect(&styled_address(relative_specifier(&file, registering), imports))
        })
        .collect();
    statements.extend(krate.linked.iter().map(|linked| {
        js.import_for_effect(&linked_registrations_specifier(&file, linked, imports))
    }));
    let program = Program::new(
        SPAN,
        SourceType::ts(),
        "",
        [],
        None,
        [],
        js.vec(statements),
        js,
    );
    Some(OutputFile {
        path: file,
        code: oxc_codegen::Codegen::new().build(&program).code,
    })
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
        let (functions, _) = function_values(
            self.index,
            &self.krate.crossing_closures,
            self.items,
            self.module,
        );
        let functions = functions.into_iter().filter_map(|symbol| {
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
