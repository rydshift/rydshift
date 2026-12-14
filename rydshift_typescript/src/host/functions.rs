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
use rydshift_ir::backend::{Items, OutputFile};
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::web::workers::{ClosureInstances, ValueInstances, WorkerFunction};
use rydshift_ir::item::{ConstantKind, Item};
use rydshift_ir::reach::reached_dependencies;
use rydshift_ir::references::{References, expression_symbols, function_symbols, item_symbols};
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;
use rydshift_ir::{Module, Origin};

use super::super::index::CrateIndex;
use super::super::paths::{
    linked_crate_specifier, module_file, registrations_file, relative_specifier, styled_address,
};
use super::super::runtime::island::IslandMember;
use super::super::{CrateContext, TsCodegen};

/// The functions a walk of the IR finds made values, each a function value is the function
/// itself: one of no type parameters, handed no caller.
struct FunctionValues<'index, 'ir> {
    index: &'index CrateIndex<'ir>,
    /// The closures a worker's message may hold, by where each is written.
    crossing: &'ir [SpanId],
    /// Those written in generic functions, with the instances each is registered for.
    instanced: &'ir [ClosureInstances],
    found: Vec<SymbolId>,
    /// Each closure written in a generic function that the module registers for its instances,
    /// beside the function.
    registered: Vec<(SymbolId, Expression)>,
    /// The function values of generic code that name none of its parameters, by where each is
    /// made.
    plain_values: &'ir [SpanId],
    /// The generic functions that register the values they make, for their instances.
    valued: &'ir [ValueInstances],
    /// Each value a generic function of `valued` makes, beside the function.
    values: Vec<(SymbolId, Expression)>,
    /// The function the walk is in.
    within: Option<SymbolId>,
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
        self.within = Some(symbol);
    }

    fn closure(&mut self, closure: &Expression) {
        if !self.crossing.contains(&closure.span) {
            return;
        }
        if self.plain_function {
            self.registers = true;
        } else if let Some(within) = self.within
            && self
                .instanced
                .iter()
                .any(|instances| instances.span == closure.span)
        {
            self.registers = true;
            self.registered.push((within, closure.clone()));
        }
    }

    fn reified(&mut self, operand: &Expression, _pointer: &Type, _worker: Option<&WorkerFunction>) {
        if matches!(operand.kind, ExpressionKind::Closure { .. }) && self.plain_function {
            self.registers = true;
        }
        // A function of no type parameters made a pointer is the item itself, which the module
        // registers under its key.
        if let ExpressionKind::Item(symbol) = operand.kind
            && plain_function(self.index, symbol)
            && !self.found.contains(&symbol)
        {
            self.found.push(symbol);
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

    fn value_made(&mut self, value: &Expression) {
        if self.plain_values.contains(&value.span) {
            self.registers = true;
        } else if let Some(within) = self.within
            && !self.plain_function
            && self.valued.iter().any(|values| values.function == within)
        {
            self.registers = true;
            self.values.push((within, value.clone()));
        }
    }
}

/// The functions of no type parameters every module of `krate` makes values of, of the items
/// `items` generates.
pub(crate) fn crate_function_values(
    index: &CrateIndex<'_>,
    krate: &rydshift_ir::Crate,
    items: &Items,
) -> Vec<SymbolId> {
    let mut functions: Vec<SymbolId> = krate
        .modules
        .iter()
        .flat_map(|module| function_values(index, krate, items, module).functions)
        .collect();
    functions.sort();
    functions.dedup();
    functions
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

/// What the code generated of `item` names, of the items `items` generates: an inherent impl is
/// reached each member on its own, and everything else whole.
pub(super) fn generated_symbols(items: &Items, item: &Item, symbols: &mut dyn References) {
    if !items.includes(item.symbol()) {
        return;
    }
    match item {
        Item::Impl(implementation) if implementation.trait_ref.is_none() => {
            for function in &implementation.functions {
                if items.includes(function.symbol) {
                    function_symbols(function, symbols);
                }
            }
            for constant in &implementation.associated_constants {
                if items.includes(constant.symbol) {
                    expression_symbols(&constant.body.value, symbols);
                }
            }
        }
        Item::Impl(_)
        | Item::Adt(_)
        | Item::TypeAlias(_)
        | Item::Constant(_)
        | Item::Function(_)
        | Item::Trait(_) => item_symbols(item, symbols),
    }
}

/// The functions `module` makes values of, of the items `items` generates, which it registers,
/// and whether it makes a trait object a worker's message can copy, or hoists a closure made a
/// function pointer, which it registers too.
fn function_values<'ir>(
    index: &CrateIndex<'ir>,
    krate: &'ir rydshift_ir::Crate,
    items: &Items,
    module: &Module,
) -> FoundValues {
    let mut values = FunctionValues {
        index,
        crossing: &krate.crossing_closures,
        instanced: &krate.closure_instances,
        plain_values: &krate.plain_values,
        valued: &krate.value_instances,
        values: Vec::new(),
        found: Vec::new(),
        registered: Vec::new(),
        within: None,
        registers: false,
        plain_function: false,
    };
    for item in &module.items {
        // What is walked outside a function is never hoisted.
        values.plain_function = false;
        generated_symbols(items, item, &mut values);
    }
    values.found.sort();
    FoundValues {
        functions: values.found,
        registers: values.registers,
        closures: values.registered,
        values: values.values,
    }
}

/// What a walk of a module finds it registers: the functions it makes values of, whether it
/// registers anything, and each closure of a generic function it registers for its instances.
struct FoundValues {
    functions: Vec<SymbolId>,
    registers: bool,
    closures: Vec<(SymbolId, Expression)>,
    /// Each value of a generic function it registers for the function's instances.
    values: Vec<(SymbolId, Expression)>,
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
pub(super) fn key(symbol: SymbolId) -> String {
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
            let found = function_values(context.index, context.krate, context.items, module);
            // The root module registers the closures of linked crates the crate's messages hold.
            let root = context
                .krate
                .modules
                .first()
                .is_some_and(|root| root.id == module.id);
            found.registers
                || context.function_values.iter().any(|symbol| {
                    context
                        .krate
                        .symbols
                        .get(*symbol)
                        .is_some_and(|declared| declared.module == module.id)
                })
                || !thread_locals(context.items, module).is_empty()
                || (root
                    && !(context.krate.linked_closure_instances.is_empty()
                        && context.krate.linked_value_instances.is_empty()))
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
            js.import_for_effect(&styled_address(
                relative_specifier(&file, registering),
                imports,
            ))
        })
        .collect();
    // A dependency the build generates nothing of has no registrations to load.
    let reached = reached_dependencies(krate, context.items);
    statements.extend(
        krate
            .linked
            .iter()
            .filter(|linked| {
                !matches!(linked.origin, Origin::Dependency { .. }) || reached.contains(&linked.key)
            })
            .map(|linked| {
                js.import_for_effect(&linked_crate_specifier(
                    &file,
                    linked,
                    &format!("{}.registrations", linked.name),
                    imports,
                ))
            }),
    );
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

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// What registers each function the module makes a value of, each thread-local it declares,
    /// under its key, and each closure of a generic function a worker's message may hold, for
    /// each instance of the function.
    pub(crate) fn value_registrations(&self) -> Vec<Statement<'a>> {
        let register = |symbol: SymbolId, value: JsExpression<'a>| {
            self.js.expr_stmt(self.js.call(
                self.island_member(IslandMember::RegisterValue),
                [self.js.string(&key(symbol)), value],
            ))
        };
        let found = function_values(self.index, self.krate, self.items, self.module);
        let mut closures = self.closure_registrations(&found.closures);
        closures.extend(self.value_registrations_of(&found.values));
        closures.extend(self.linked_closure_registrations());
        closures.extend(self.linked_value_registrations());
        // Each is registered where it is declared, which has made it before anything registers:
        // a module that imports it may run while the declaring module waits on its imports.
        let functions = self.function_values.iter().filter_map(|symbol| {
            let declared = self.krate.symbols.get(*symbol)?;
            (declared.module == self.module.id)
                .then(|| register(*symbol, self.symbol(*symbol, declared.span)))
        });
        let locals = thread_locals(self.items, self.module)
            .into_iter()
            .filter_map(|symbol| {
                let span = self.krate.symbols.get(symbol)?.span;
                Some(register(symbol, self.static_cell(symbol, span)))
            });
        functions.chain(locals).chain(closures).collect()
    }
}
