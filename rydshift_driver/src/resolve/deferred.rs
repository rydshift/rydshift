//! What cannot be translated in a dependency is kept with the unit it is in: a free item, or a
//! member of an inherent impl (`ReachUnit`). Only what translated code reaches of a dependency
//! is generated, so a unit that cannot be translated fails the build only where something
//! reaches it, and a unit that uses one fails with it.

use std::collections::{BTreeMap, BTreeSet};

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_span::Span;
use rydshift_ir::Module;
use rydshift_ir::held::HeldItems;
use rydshift_ir::island::classification::Owner;
use rydshift_ir::item::Item;
use rydshift_ir::link::{Diagnostic, Failure};
use rydshift_ir::reach::ReachUnit;
use rydshift_ir::symbol::{Location, ModuleId, SymbolId};

use super::Resolver;

/// What a session does with what it cannot translate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Errors {
    /// It reports it: the crate is the package's, all of which is translated.
    Reported,
    /// It keeps it with the item it is in: the crate is a dependency.
    Deferred,
}

/// What a dependency's session has kept.
#[derive(Default)]
pub(super) struct Deferred {
    /// By the unit each is in.
    items: BTreeMap<SymbolId, Vec<Diagnostic>>,
    /// About declarations that are not items of the IR, which nothing can name.
    unnamed: Vec<Diagnostic>,
}

impl Resolver<'_> {
    /// Keeps a diagnostic with the unit `owner` is, or is declared in, or else the one whose
    /// source holds `span`.
    pub(super) fn defer(
        &self,
        span: Span,
        owner: Option<DefId>,
        message: String,
        help: Option<String>,
        note: Option<String>,
    ) {
        let diagnostic = Diagnostic {
            message,
            location: self.location(span),
            help,
            note,
        };
        let item = owner
            .and_then(|owner| self.unit_of(owner))
            .or_else(|| self.unit_at(span))
            .and_then(|item| self.symbol_of(item.to_def_id()));
        let mut deferred = self.deferred.borrow_mut();
        match item {
            Some(item) => deferred.items.entry(item).or_default().push(diagnostic),
            None => deferred.unnamed.push(diagnostic),
        }
    }

    /// Keeps a rejection with the item it rejects.
    pub(super) fn defer_rejection(
        &self,
        owner: Owner,
        span: Span,
        message: String,
        help: Option<String>,
        note: Option<String>,
    ) {
        let owner = match owner {
            Owner::Item(symbol) => self.def_id_of(symbol),
            Owner::Module(_) => None,
        };
        self.defer(span, owner, message, help, note);
    }

    /// The unit `def_id` is, or is declared in: an item of a module, or a member of an
    /// inherent impl that is one.
    fn unit_of(&self, def_id: DefId) -> Option<LocalDefId> {
        let mut current = def_id.as_local()?;
        loop {
            if current == rustc_hir::def_id::CRATE_DEF_ID {
                return None;
            }
            let parent = self.tcx.local_parent(current);
            if self.tcx.def_kind(parent) == DefKind::Mod {
                return (self.tcx.def_kind(current) != DefKind::Mod).then_some(current);
            }
            if self.is_inherent_impl(parent)
                && self.tcx.def_kind(self.tcx.local_parent(parent)) == DefKind::Mod
            {
                return Some(current);
            }
            current = parent;
        }
    }

    fn is_inherent_impl(&self, def_id: LocalDefId) -> bool {
        self.tcx.def_kind(def_id) == DefKind::Impl { of_trait: false }
    }

    /// The unit of the module being resolved whose source holds `span`.
    fn unit_at(&self, span: Span) -> Option<LocalDefId> {
        let module = self.current.get()?;
        let (module, _) = self.module_ids.iter().find(|(_, id)| **id == module)?;
        let item = super::items::free_items(self, *module)
            .into_iter()
            .find(|item| self.tcx.source_span(*item).contains(span))?;
        if !self.is_inherent_impl(item) {
            return Some(item);
        }
        Some(
            self.tcx
                .associated_item_def_ids(item)
                .iter()
                .filter_map(|member| member.as_local())
                .find(|member| self.tcx.source_span(*member).contains(span))
                .unwrap_or(item),
        )
    }

    pub(super) fn def_id_of(&self, symbol: SymbolId) -> Option<DefId> {
        self.def_ids.borrow().get(&symbol).copied()
    }

    /// Where `span` is, in the source the code it is in was written in.
    pub(super) fn location(&self, span: Span) -> Location {
        let source_map = self.tcx.sess.source_map();
        let start = source_map.lookup_char_pos(span.source_callsite().lo());
        Location {
            file: source_map
                .filename_for_diagnostics(&start.file.name)
                .to_string(),
            line: start.line,
            column: start.col.0.saturating_add(1),
        }
    }

    /// The unit each item of the crate is, or is declared in.
    fn units_by_symbol(&self) -> BTreeMap<SymbolId, SymbolId> {
        self.symbol_ids
            .borrow()
            .iter()
            .filter_map(|(def_id, symbol)| {
                let unit = self.unit_of(*def_id)?;
                Some((*symbol, self.symbol_of(unit.to_def_id())?))
            })
            .collect()
    }

    /// Takes out of `modules` every unit that cannot be translated, and every unit that uses
    /// one, and returns them with what each was kept with.
    pub(super) fn settle_failures(&self, modules: &mut [Module], held: &HeldItems) -> Vec<Failure> {
        let free = self.units_by_symbol();
        let deferred = std::mem::take(&mut *self.deferred.borrow_mut());
        let mut failed = deferred.items;
        let units: Vec<ReachUnit> = modules
            .iter()
            .flat_map(|module| &module.items)
            .flat_map(|item| held.units_of(item))
            .collect();
        for unit in &units {
            let published_without = self
                .def_id_of(unit.symbol)
                .is_some_and(|def_id| self.absent.contains(&super::item_path(self.tcx, def_id)));
            if published_without && !failed.contains_key(&unit.symbol) {
                let diagnostic = Diagnostic {
                    message: format!(
                        "rydshift: the published translation of its crate does not have `{}`, which the compiler that published it could not translate",
                        self.described(unit.symbol)
                    ),
                    location: self.symbol_location(unit.symbol),
                    help: None,
                    note: None,
                };
                failed.insert(unit.symbol, vec![diagnostic]);
            }
        }
        loop {
            let mut newly = Vec::new();
            for unit in &units {
                if failed.contains_key(&unit.symbol) {
                    continue;
                }
                // What fails with what it uses says why that does too, down to the cause. An item
                // declared inside the unit that is a unit of its own, as a function nested in a
                // method is, fails it as any other does.
                let cause = unit.uses.iter().find_map(|used| {
                    if *used != unit.symbol
                        && let Some(why) = failed.get(used)
                    {
                        return Some((self.described(*used), why.clone()));
                    }
                    let own = free.get(used).copied().unwrap_or(*used);
                    if own != unit.symbol
                        && let Some(why) = failed.get(&own)
                    {
                        return Some((self.described(own), why.clone()));
                    }
                    self.linked_failure(*used)
                        .map(|failure| (failure.path.clone(), failure.diagnostics.clone()))
                });
                if let Some(cause) = cause {
                    newly.push((unit.symbol, cause));
                }
            }
            if newly.is_empty() {
                break;
            }
            for (symbol, (cause, why)) in newly {
                let diagnostic = Diagnostic {
                    message: format!(
                        "rydshift: `{}` uses `{cause}`, which cannot be translated",
                        self.described(symbol)
                    ),
                    location: self.symbol_location(symbol),
                    help: None,
                    note: None,
                };
                failed.insert(symbol, std::iter::once(diagnostic).chain(why).collect());
            }
        }
        for module in modules.iter_mut() {
            module
                .items
                .retain(|item| !failed.contains_key(&item.symbol()));
            for item in &mut module.items {
                if let Item::Impl(implementation) = item {
                    implementation
                        .functions
                        .retain(|function| !failed.contains_key(&function.symbol));
                    implementation
                        .associated_constants
                        .retain(|constant| !failed.contains_key(&constant.symbol));
                }
            }
        }
        let mut failures: Vec<Failure> = failed
            .into_iter()
            .map(|(item, diagnostics)| Failure {
                symbols: free
                    .iter()
                    .filter_map(|(symbol, top)| (*top == item).then_some(*symbol))
                    .chain(std::iter::once(item))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect(),
                path: self.described(item),
                diagnostics,
            })
            .collect();
        if !deferred.unnamed.is_empty() {
            failures.push(Failure {
                symbols: Vec::new(),
                path: self
                    .tcx
                    .crate_name(rustc_hir::def_id::LOCAL_CRATE)
                    .to_string(),
                diagnostics: deferred.unnamed,
            });
        }
        failures
    }

    /// Reports every unit of `modules` that uses an item of a linked crate that cannot be
    /// translated. Its module is left out of the crate.
    pub(super) fn reject_linked_failures(&self, modules: &[Module], held: &HeldItems) {
        if self.linked_failures.is_empty() {
            return;
        }
        for module in modules {
            for unit in module.items.iter().flat_map(|item| held.units_of(item)) {
                let Some(failure) = unit.uses.iter().find_map(|used| self.linked_failure(*used))
                else {
                    continue;
                };
                let symbol = unit.symbol;
                let Some(def_id) = self.def_id_of(symbol) else {
                    continue;
                };
                let mut diagnostic = self.tcx.dcx().struct_span_err(
                    self.tcx.def_span(def_id),
                    format!(
                        "rydshift: `{}` uses `{}`, which cannot be translated",
                        self.described(symbol),
                        failure.path
                    ),
                );
                for cause in &failure.diagnostics {
                    diagnostic.note(format!("{}: {}", cause.location, cause.message));
                }
                self.failure.set(Some(diagnostic.emit_err()));
                self.failed_modules.borrow_mut().insert(module.id);
            }
        }
    }

    /// Reports that `target`, which the `pub use` at `span` gives by name, cannot be translated:
    /// why its crate's translation does not have it, where it says.
    pub(super) fn reject_reexport(&self, item: SymbolId, target: DefId, span: Span) {
        let mut diagnostic = self.tcx.dcx().struct_span_err(
            span,
            format!(
                "rydshift: `{}`, which is re-exported here, cannot be translated",
                self.tcx.def_path_str(target)
            ),
        );
        let causes = self
            .linked_failure(item)
            .into_iter()
            .flat_map(|failure| &failure.diagnostics);
        for cause in causes {
            diagnostic.note(format!("{}: {}", cause.location, cause.message));
        }
        self.failure.set(Some(diagnostic.emit_err()));
    }

    /// Leaves out every module that names an item of a module left out, until none does: the
    /// build has failed with the cause, and what names a missing item cannot be generated.
    pub(super) fn leave_out_dependents(&self, modules: &[Module], held: &HeldItems) {
        let mut failed = self.failed_modules.borrow_mut();
        if failed.is_empty() {
            return;
        }
        let symbols = self.symbols.borrow();
        loop {
            let newly: Vec<ModuleId> = modules
                .iter()
                .filter(|module| !failed.contains(&module.id))
                .filter(|module| {
                    module
                        .items
                        .iter()
                        .flat_map(|item| held.units_of(item))
                        .any(|unit| {
                            unit.uses.iter().any(|used| {
                                symbols
                                    .get(*used)
                                    .is_some_and(|symbol| failed.contains(&symbol.module))
                            })
                        })
                })
                .map(|module| module.id)
                .collect();
            if newly.is_empty() {
                return;
            }
            failed.extend(newly);
        }
    }

    /// Whether `symbol` is an item of a linked crate that could not be translated.
    pub(in crate::resolve) fn is_linked_failure(&self, symbol: SymbolId) -> bool {
        self.linked_failures.contains_key(&symbol)
    }

    /// The failure of a linked crate `symbol` is one of the items of.
    fn linked_failure(&self, symbol: SymbolId) -> Option<&Failure> {
        let index = self.linked_failures.get(&symbol)?;
        self.linked_failure_list.get(*index)
    }

    /// The path of an item of the crate from outside it, for a diagnostic.
    fn described(&self, symbol: SymbolId) -> String {
        match self.def_id_of(symbol) {
            Some(def_id) => format!(
                "{}::{}",
                self.tcx.crate_name(rustc_hir::def_id::LOCAL_CRATE),
                self.tcx.def_path_str(def_id)
            ),
            None => self
                .symbols
                .borrow()
                .get(symbol)
                .map_or_else(|| "an item".to_owned(), |declared| declared.name.clone()),
        }
    }

    /// Where the item `symbol` is declared, or the crate's root for an id that names none.
    fn symbol_location(&self, symbol: SymbolId) -> Location {
        let def_id = self
            .def_id_of(symbol)
            .unwrap_or_else(|| rustc_hir::def_id::CRATE_DEF_ID.to_def_id());
        self.location(self.tcx.def_span(def_id))
    }
}
