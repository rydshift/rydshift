//! What a module imports, and what a binary's root module ends with.

use std::collections::BTreeMap;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::symbol::{ModuleId, SpanId};
use rydshift_ir::{CrateKind, Entry, Linked, Termination};

use super::TsCodegen;
use super::island::has_island;
use super::paths::{
    import_specifier, island_loader_file, linked_crate_specifier, module_file, payload_modules,
    relative_specifier, std_locations_file, styled,
};
use super::runtime::island::ISLAND_BINDING;
use super::runtime::kernels::KERNELS_ENTRY;
use super::runtime::process::ProcessMethod;
use super::runtime::{RUNTIME_MODULE, RuntimeValue};
use super::std_locations::has_std_locations;

/// The entry of the runtime's package a worker's module imports before anything else, which
/// holds the messages that reach the worker before the program listens for them.
const HELD_ENTRY: &str = "held";

impl<'a> TsCodegen<'_, 'a> {
    /// What the module imports the runtime by.
    fn runtime_module(&self) -> &str {
        self.program.runtime.as_deref().unwrap_or(RUNTIME_MODULE)
    }

    /// A worker's module's first import: the runtime's entry that holds the messages a later
    /// import's await would otherwise let reach no listener.
    pub(super) fn held_import(&self) -> Statement<'a> {
        self.js
            .import_for_effect(&format!("{}/{HELD_ENTRY}", self.runtime_module()))
    }

    /// The module's imports: the runtime's values and types, other modules, then the crate's
    /// island.
    pub(super) fn import_statements(&self) -> Vec<Statement<'a>> {
        let js = &self.js;
        let mut statements = Vec::new();
        let own_file = module_file(self.krate, self.module);
        if has_std_locations(self.krate) {
            statements.push(js.import_for_effect(&styled(
                relative_specifier(&own_file, &std_locations_file(self.krate)),
                self.program.imports,
            )));
        }
        // A binary's island is the program's, and is claimed before anything of the program
        // runs: before a library it imports loads an island of its own.
        let is_binary_root =
            matches!(self.krate.kind, CrateKind::Binary { .. }) && self.module.path.is_empty();
        // So is a library's before a package it imports, whose island functions it holds, loads
        // an island of its own.
        let holds = self.krate.linked.iter().any(Linked::holds_published_island);
        if (is_binary_root || holds)
            && has_island(self.krate)
            && !(is_binary_root && self.island_local.borrow().is_some())
        {
            statements.push(js.import_for_effect(&styled(
                relative_specifier(&own_file, &island_loader_file(self.krate)),
                self.program.imports,
            )));
        }
        if is_binary_root && let Some(local) = self.island_local.borrow().as_ref() {
            statements.push(js.import(
                &[(ISLAND_BINDING.to_string(), local.clone())],
                &styled(
                    relative_specifier(&own_file, &island_loader_file(self.krate)),
                    self.program.imports,
                ),
                false,
            ));
        }
        // The kernels are an entry of the runtime's own, which loads their WebAssembly: only a
        // program that calls one imports it.
        let (kernels, values): (Vec<RuntimeValue>, Vec<RuntimeValue>) = self
            .runtime_values
            .borrow()
            .iter()
            .partition(|value| **value == RuntimeValue::Kernels);
        let named = |values: Vec<RuntimeValue>| -> Vec<(String, String)> {
            values
                .into_iter()
                .map(|value| {
                    (
                        value.as_str().to_string(),
                        self.runtime_local(value.as_str()).to_string(),
                    )
                })
                .collect()
        };
        let values = named(values);
        if !values.is_empty() {
            statements.push(js.import(&values, self.runtime_module(), false));
        }
        let kernels = named(kernels);
        if !kernels.is_empty() {
            statements.push(js.import(
                &kernels,
                &format!("{}/{KERNELS_ENTRY}", self.runtime_module()),
                false,
            ));
        }
        let types: Vec<(String, String)> = self
            .runtime_types
            .borrow()
            .iter()
            .filter(|ty| {
                self.runtime_values
                    .borrow()
                    .iter()
                    .all(|value| value.as_str() != ty.as_str())
            })
            .map(|ty| {
                (
                    ty.as_str().to_string(),
                    self.runtime_local(ty.as_str()).to_string(),
                )
            })
            .collect();
        if !types.is_empty() {
            statements.push(js.import(&types, self.runtime_module(), true));
        }
        let mut by_module: BTreeMap<ModuleId, Vec<(String, String)>> = BTreeMap::new();
        for (id, local) in self.imports.borrow().iter() {
            if let (Some(symbol), Some(exported)) =
                (self.krate.symbols.get(*id), self.naming.symbols.get(id))
            {
                by_module
                    .entry(symbol.module)
                    .or_default()
                    .push((exported.binding.clone(), local.clone()));
            }
        }
        let value_imports = self.imports.borrow();
        let mut type_by_module: BTreeMap<ModuleId, Vec<(String, String)>> = BTreeMap::new();
        for (id, local) in self.type_imports.borrow().iter() {
            if value_imports.contains_key(id) {
                continue;
            }
            if let (Some(symbol), Some(exported)) =
                (self.krate.symbols.get(*id), self.naming.symbols.get(id))
            {
                type_by_module
                    .entry(symbol.module)
                    .or_default()
                    .push((exported.binding.clone(), local.clone()));
            }
        }
        for ((id, form), local) in self.record_imports.borrow().iter() {
            if let (Some(symbol), Some(names)) =
                (self.krate.symbols.get(*id), self.naming.records.get(id))
            {
                type_by_module
                    .entry(symbol.module)
                    .or_default()
                    .push((names.get(*form).to_owned(), local.clone()));
            }
        }
        for ((implementation, name), local) in self.lambda_imports.borrow().iter() {
            if let Some(symbol) = self.krate.symbols.get(*implementation) {
                type_by_module
                    .entry(symbol.module)
                    .or_default()
                    .push((name.clone(), local.clone()));
            }
        }
        // What makes a linked crate's closures and values at the instances the root module
        // registers is registered before it asks for them.
        for module in self.linked_maker_modules() {
            if !by_module.contains_key(&module)
                && let Some(source) = self.index.module(module)
            {
                statements.push(js.import_for_effect(&import_specifier(
                    &own_file,
                    self.krate,
                    source,
                    self.program.imports,
                )));
            }
        }
        for (module, names) in by_module {
            if let Some(source) = self.index.module(module) {
                let specifier =
                    import_specifier(&own_file, self.krate, source, self.program.imports);
                statements.push(js.import(&names, &specifier, false));
            }
        }
        for (module, names) in type_by_module {
            if let Some(source) = self.index.module(module) {
                let specifier =
                    import_specifier(&own_file, self.krate, source, self.program.imports);
                statements.push(js.import(&names, &specifier, true));
            }
        }
        // What registers the payloads the island may give back runs before the module calls it.
        if self.island_local.borrow().is_some() {
            for module in payload_modules(self.krate) {
                if module.id != self.module.id {
                    let specifier =
                        import_specifier(&own_file, self.krate, module, self.program.imports);
                    statements.push(js.import_for_effect(&specifier));
                }
            }
        }
        for (key, local) in self.linked_islands.borrow().iter() {
            if let Some(linked) = self.krate.linked_crate(*key) {
                statements.push(js.import(
                    &[(ISLAND_BINDING.to_string(), local.clone())],
                    &linked_crate_specifier(
                        &own_file,
                        linked,
                        &format!("{}.island", linked.name),
                        self.program.imports,
                    ),
                    false,
                ));
            }
        }
        if let (false, Some(local)) = (is_binary_root, self.island_local.borrow().as_ref()) {
            let specifier = styled(
                relative_specifier(&own_file, &island_loader_file(self.krate)),
                self.program.imports,
            );
            statements.push(js.import(
                &[(ISLAND_BINDING.to_string(), local.clone())],
                &specifier,
                false,
            ));
        }
        statements
    }

    /// `$Process.run(main)`, which a binary's root module ends with. A `main` that returns
    /// something other than `()` is run with what reports the status it ends the process with.
    pub(super) fn entry_statement(&self, entry: &Entry) -> Option<Statement<'a>> {
        let symbol = self.krate.symbols.get(entry.symbol)?;
        if symbol.module != self.module.id {
            return None;
        }
        let main = self.symbol(entry.symbol, symbol.span);
        let call = match &entry.termination {
            Termination::Unit => self.js.call(
                self.runtime_member(RuntimeValue::Process, ProcessMethod::Run.as_str()),
                [main],
            ),
            termination => self.js.call(
                self.runtime_member(RuntimeValue::Process, ProcessMethod::RunReporting.as_str()),
                [main, self.report(termination, symbol.span)?],
            ),
        };
        Some(self.js.expr_stmt(call))
    }

    /// The function that gives the status a value `main` returns ends the process with.
    fn report(&self, termination: &Termination, span: SpanId) -> Option<JsExpression<'a>> {
        Some(match termination {
            Termination::Unit => {
                self.runtime_member(RuntimeValue::Process, ProcessMethod::ReportUnit.as_str())
            }
            Termination::ExitCode => self.runtime_member(
                RuntimeValue::Process,
                ProcessMethod::ReportExitCode.as_str(),
            ),
            Termination::Result { ok, error } => self.js.call(
                self.runtime_member(RuntimeValue::Process, ProcessMethod::ReportResult.as_str()),
                [
                    self.report(ok, span)?,
                    self.fmt_record_for_bound(error, span)?,
                ],
            ),
        })
    }
}
