//! What a module re-exports: `export … from` the module that declares each item, under the name
//! the module gives it. A module re-exported whole is a file at its path that gives everything
//! the one it stands for does.

use std::collections::{BTreeMap, HashMap};

use oxc_ast::ast::Statement;
use rydshift_ir::Module;
use rydshift_ir::call::TraitId;
use rydshift_ir::item::{FunctionKind, Item};
use rydshift_ir::reexport::{Reexport, Reexports};
use rydshift_ir::symbol::{ModuleId, SymbolId};

use super::TsCodegen;
use super::names::{NameScope, value_case};
use super::naming::promises;
use super::naming::records::{RecordForm, RecordNames};
use super::paths::{import_specifier, module_file};

/// What a module names an item it re-exports.
pub(super) struct ReexportName {
    name: String,
    /// The function itself, where `name` is the promise a JavaScript caller gets of it.
    future: Option<String>,
    /// The record types of a trait.
    records: Option<RecordNames>,
}

/// The items the modules re-export, which their names are made by.
pub(super) fn reexported<'ir>(modules: &[&'ir Module]) -> HashMap<SymbolId, &'ir Item> {
    let mut wanted: HashMap<SymbolId, Option<&'ir Item>> = modules
        .iter()
        .flat_map(|module| module.reexports.items())
        .map(|reexport| (reexport.item, None))
        .collect();
    if wanted.is_empty() {
        return HashMap::new();
    }
    for item in modules.iter().flat_map(|module| &module.items) {
        if let Some(found) = wanted.get_mut(&item.symbol()) {
            *found = Some(item);
        }
    }
    wanted
        .into_iter()
        .filter_map(|(symbol, item)| Some((symbol, item?)))
        .collect()
}

impl ReexportName {
    /// The name of `item`, re-exported as `name`, in the module whose names are `scope`'s.
    fn fresh(scope: &mut NameScope, name: &str, item: &Item) -> Self {
        let wanted = match item {
            Item::Function(function) => match function.kind {
                FunctionKind::Function => value_case(name),
                FunctionKind::Constant => name.to_owned(),
            },
            Item::Adt(_)
            | Item::TypeAlias(_)
            | Item::Constant(_)
            | Item::Trait(_)
            | Item::Impl(_) => name.to_owned(),
        };
        ReexportName {
            name: scope.fresh(&wanted),
            future: matches!(item, Item::Function(function) if promises(function))
                .then(|| scope.fresh(&format!("{wanted}Future"))),
            records: matches!(item, Item::Trait(_)).then(|| RecordNames::fresh(scope, name)),
        }
    }

    /// The names `module` gives what it re-exports, in order: they come before those of its own
    /// generated code, which no Rust code names.
    pub(super) fn of_module(
        scope: &mut NameScope,
        module: &Module,
        items: &HashMap<SymbolId, &Item>,
    ) -> Vec<Option<Self>> {
        module
            .reexports
            .items()
            .iter()
            .map(|reexport| {
                let item = items.get(&reexport.item)?;
                Some(Self::fresh(scope, &reexport.name, item))
            })
            .collect()
    }
}

/// What a module gives of another: the names of values, and of what is a type alone.
#[derive(Default)]
struct Given {
    values: Vec<(String, String)>,
    types: Vec<(String, String)>,
}

impl<'a> TsCodegen<'_, 'a> {
    /// The statements that give what the module re-exports.
    pub(super) fn reexport_statements(&self) -> Vec<Statement<'a>> {
        let own_file = module_file(self.krate, self.module);
        let specifier = |module: ModuleId| {
            let source = self.index.module(module)?;
            Some(import_specifier(
                &own_file,
                self.krate,
                source,
                self.program.imports,
            ))
        };
        let reexports = match &self.module.reexports {
            Reexports::Items(reexports) => reexports,
            Reexports::Whole(module) => {
                return specifier(*module)
                    .map(|source| self.js.export_everything(&source))
                    .into_iter()
                    .collect();
            }
        };
        let Some(names) = self.naming.reexports.get(&self.module.id) else {
            return Vec::new();
        };
        let mut given: BTreeMap<ModuleId, Given> = BTreeMap::new();
        for (reexport, name) in reexports.iter().zip(names) {
            let (Some(name), Some(symbol)) = (name, self.krate.symbols.get(reexport.item)) else {
                continue;
            };
            self.give(reexport, name, given.entry(symbol.module).or_default());
        }
        let mut statements = Vec::new();
        for (module, given) in given {
            let Some(source) = specifier(module) else {
                continue;
            };
            if !given.values.is_empty() {
                statements.push(self.js.export_from(&given.values, &source, false));
            }
            if !given.types.is_empty() {
                statements.push(self.js.export_from(&given.types, &source, true));
            }
        }
        statements
    }

    /// Adds to `given` what `reexport` gives: a type with the object of its methods, where it
    /// has any a module names; a trait as its record types.
    fn give(&self, reexport: &Reexport, name: &ReexportName, given: &mut Given) {
        let (Some(item), Some(declared)) = (
            self.index.item_of(reexport.item),
            self.naming.symbols.get(&reexport.item),
        ) else {
            return;
        };
        let pair = (declared.binding.clone(), name.name.clone());
        match item {
            Item::Adt(_) => {
                let methods = reexport
                    .members
                    .iter()
                    .any(|member| self.index.function(*member).is_some());
                if methods {
                    given.values.push(pair);
                } else {
                    given.types.push(pair);
                }
            }
            Item::TypeAlias(_) => given.types.push(pair),
            Item::Constant(_) => given.values.push(pair),
            Item::Function(function) => {
                match (
                    self.naming.promised.get(&function.symbol),
                    name.future.as_ref(),
                ) {
                    (Some(promised), Some(future)) => {
                        given.values.push((promised.clone(), name.name.clone()));
                        given
                            .values
                            .push((declared.binding.clone(), future.clone()));
                    }
                    (None, _) | (_, None) => given.values.push(pair),
                }
            }
            Item::Trait(trait_item) => {
                if self.names_its_vtable(trait_item.symbol) {
                    given.types.push(pair);
                }
                let (Some(declared), Some(records)) = (
                    self.naming.records.get(&trait_item.symbol),
                    name.records.as_ref(),
                ) else {
                    return;
                };
                let mut forms = vec![RecordForm::Record];
                if trait_item.dyn_compatible {
                    forms.push(RecordForm::Object);
                }
                if self.has_types(TraitId::User(trait_item.symbol)) {
                    forms.push(RecordForm::Types);
                    if !self.trait_types(trait_item).nested.is_empty() {
                        forms.push(RecordForm::Nested);
                    }
                }
                given.types.extend(
                    forms
                        .into_iter()
                        .map(|form| (declared.get(form).to_owned(), records.get(form).to_owned())),
                );
            }
            // `pub use` names no impl.
            Item::Impl(_) => {}
        }
    }
}
