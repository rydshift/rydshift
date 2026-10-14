//! What a module imports, and what a binary's root module ends with.

use std::collections::BTreeMap;

use oxc_ast::ast::Statement;

use super::TsCodegen;
use super::paths::{island_loader_file, module_file, relative_specifier};
use super::runtime::island::ISLAND_BINDING;
use super::runtime::process::ProcessMethod;
use super::runtime::{RUNTIME_MODULE, RuntimeValue};
use crate::ir::call::Proof;
use crate::ir::symbol::{ModuleId, SymbolId};

impl<'a> TsCodegen<'_, 'a> {
    /// The module's imports: the runtime's values and types, other modules, then the crate's
    /// island.
    pub(super) fn import_statements(&self) -> Vec<Statement<'a>> {
        let js = &self.js;
        let mut statements = Vec::new();
        let values: Vec<(String, String)> = self
            .runtime_values
            .borrow()
            .iter()
            .map(|value| {
                (
                    value.as_str().to_string(),
                    self.runtime_local(value.as_str()).to_string(),
                )
            })
            .collect();
        if !values.is_empty() {
            statements.push(js.import(&values, RUNTIME_MODULE, false));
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
            statements.push(js.import(&types, RUNTIME_MODULE, true));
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
        let own_file = module_file(self.krate, self.module);
        for (module, names) in by_module {
            if let Some(source) = self.index.module(module) {
                let specifier = relative_specifier(&own_file, &module_file(self.krate, source));
                statements.push(js.import(&names, &specifier, false));
            }
        }
        for (module, names) in type_by_module {
            if let Some(source) = self.index.module(module) {
                let specifier = relative_specifier(&own_file, &module_file(self.krate, source));
                statements.push(js.import(&names, &specifier, true));
            }
        }
        if let Some(local) = self.island_local.borrow().as_ref() {
            let specifier = relative_specifier(&own_file, &island_loader_file(self.krate));
            statements.push(js.import(
                &[(ISLAND_BINDING.to_string(), local.clone())],
                &specifier,
                false,
            ));
        }
        statements
    }

    /// `$Process.run(main)`, which a binary's root module ends with. A `main` that returns a
    /// `Result` is run with the record that prints its error.
    pub(super) fn entry_statement(
        &self,
        entry: SymbolId,
        failure: Option<&Proof>,
    ) -> Option<Statement<'a>> {
        let symbol = self.krate.symbols.get(entry)?;
        if symbol.module != self.module.id {
            return None;
        }
        let main = self.symbol(entry, symbol.span);
        let call = match failure {
            Some(proof) => self.js.call(
                self.runtime_member(RuntimeValue::Process, ProcessMethod::RunResult.as_str()),
                [main, self.fmt_record_for_bound(proof, symbol.span)?],
            ),
            None => self.js.call(
                self.runtime_member(RuntimeValue::Process, ProcessMethod::Run.as_str()),
                [main],
            ),
        };
        Some(self.js.expr_stmt(call))
    }
}
