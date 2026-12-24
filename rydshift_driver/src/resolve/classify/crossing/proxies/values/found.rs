//! What a classification finds of a crate's island values and adapters, which the crate is analysed
//! again with where it was not.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::TyCtxt;
use rydshift_ir::island::adapters::{self, SourceEdit};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::refusals::UnproxiedMethod;
use rydshift_ir::island::manifest::Position;
use rydshift_ir::island::shim::values::{Families, homed_module};
use rydshift_ir::symbol::SymbolId;

use super::super::adapters::Adapting;
use super::super::path_named;
use super::Family;
use super::homes::values_of;
use super::visible::Visible;
use super::written::{self, ValueFunction};
use crate::resolve::Resolver;
use crate::resolve::classify::home::place::{place, shared_files};

/// The island values the crate is analysed with, and those its classification found.
#[derive(Default)]
pub(in crate::resolve) struct IslandValues<'tcx> {
    /// The name of each family whose code the analysis was run with.
    pub(in crate::resolve) injected: BTreeSet<String>,
    /// The unstable features the analysis enabled for that code.
    pub(in crate::resolve) injected_features: BTreeSet<String>,
    /// The program's code of each family the classification found, by the name of its
    /// parameter's island value.
    pub(in crate::resolve) written: BTreeMap<String, String>,
    /// Each family found, by the same name.
    pub(in crate::resolve) families: BTreeMap<String, Family<'tcx>>,
    /// Each island function of a method of an island value, by its name: the family's name, and
    /// what it calls.
    pub(in crate::resolve) functions: BTreeMap<String, (String, ValueFunction<'tcx>)>,
    /// The unstable features of the standard library the code of each family uses.
    pub(in crate::resolve) features: BTreeMap<String, BTreeSet<String>>,
    /// The generic functions whose proxies found each family: the program needs a family's
    /// code only where one of them is an export of the island.
    pub(in crate::resolve) finders: BTreeMap<String, BTreeSet<SymbolId>>,
    /// The paths the code at the root names items by, found as the first family is.
    pub(in crate::resolve) visible: Option<Visible>,
    /// The paths the code written into each other module names items by (`homes.rs`).
    pub(in crate::resolve) homed_visible: FxHashMap<LocalDefId, Visible>,
    /// The source files more than one module is, found as the first family with a home is.
    shared: Option<BTreeSet<PathBuf>>,
    /// The functions of the crate that cross by an adapter, and what those stand on.
    pub(in crate::resolve) adapting: Adapting,
}

impl<'tcx> IslandValues<'tcx> {
    /// Keeps `family` and its code, or why it has none, and gives the module of island values
    /// its code is written in, as code anywhere that module is seen names it.
    pub(in super::super) fn found(
        &mut self,
        resolver: &Resolver<'tcx>,
        mut family: Family<'tcx>,
        finder: Option<SymbolId>,
    ) -> Result<String, UnproxiedMethod> {
        let tcx = resolver.tcx;
        let name = family.root().to_owned();
        self.finders.entry(name.clone()).or_default().extend(finder);
        if let Some(known) = self.families.get(&name) {
            return Ok(values_of(tcx, known.home));
        }
        let root = self.visible.get_or_insert_with(|| Visible::of(tcx));
        family.homed(tcx, root);
        if let Some(home) = family.home {
            self.writable(tcx, home)?;
        }
        let visible = match family.home {
            None => self.visible.get_or_insert_with(|| Visible::of(tcx)),
            Some(home) => self
                .homed_visible
                .entry(home)
                .or_insert_with(|| Visible::from_module(tcx, home)),
        };
        let (text, functions, features) =
            written::program(resolver, &family, visible, &self.injected_features)?;
        let text = visible.renamed(&text);
        self.features.insert(name.clone(), features);
        for function in functions {
            self.functions
                .insert(function.name.clone(), (name.clone(), function));
        }
        let values = values_of(tcx, family.home);
        self.written.insert(name.clone(), text);
        self.families.insert(name, family);
        Ok(values)
    }

    /// Whether the code of island values can be written at the end of `home`, the module what it
    /// names is private to.
    pub(in super::super) fn writable(
        &mut self,
        tcx: TyCtxt<'_>,
        home: LocalDefId,
    ) -> Result<(), UnproxiedMethod> {
        let shared = self.shared.get_or_insert_with(|| {
            let modules: Vec<LocalDefId> = tcx
                .hir_crate_items(())
                .definitions()
                .filter(|def| tcx.def_kind(*def) == DefKind::Mod)
                .collect();
            shared_files(tcx, &modules)
        });
        place(tcx, home, shared)
            .map(|_| ())
            .map_err(|why| UnproxiedMethod::Unhomed {
                module: path_named(tcx, home.to_def_id()),
                why: Box::new(why),
            })
    }

    /// The paths code written in `home` names items by: the root's where it is none.
    pub(in crate::resolve) fn visible_in(&self, home: Option<LocalDefId>) -> Option<&Visible> {
        match home {
            None => self.visible.as_ref(),
            Some(home) => self.homed_visible.get(&home),
        }
    }

    /// The families the program's code of which the crate is analysed with: those a generic
    /// function among `exported` found, those an adapter stands on, and those it is analysed with.
    fn needed(&self, exported: &BTreeSet<SymbolId>) -> BTreeSet<&String> {
        self.written
            .keys()
            .filter(|name| {
                self.injected.contains(*name)
                    || self.adapting.families.contains(*name)
                    || self
                        .finders
                        .get(*name)
                        .is_some_and(|finders| !finders.is_disjoint(exported))
            })
            .chain(self.adapting.helpers.keys())
            .collect()
    }

    /// Whether the crate was analysed with exactly what it needs where `exported` are the island's exports.
    pub(in crate::resolve) fn settled(&self, exported: &BTreeSet<SymbolId>) -> bool {
        // Code an earlier analysis needed and this one found no longer needs leaves functions in
        // the crate the island no longer writes: the crate is analysed again without it.
        let needed = self.needed(exported);
        needed.len() == self.injected.len()
            && needed.iter().all(|name| self.injected.contains(*name))
    }

    /// What the crate is analysed with again: the program's code of all it needs, and the adapters
    /// found so far.
    pub(in crate::resolve) fn analysed_next(
        &self,
        resolver: &Resolver<'tcx>,
        exported: &BTreeSet<SymbolId>,
    ) -> Families {
        let needed = self.needed(exported);
        let helpers = || {
            self.adapting
                .helpers
                .iter()
                .filter(|(name, _)| needed.contains(name))
        };
        // The code of each family and helper with a home is written there, one module of island
        // values in each.
        let mut homed: BTreeMap<String, (LocalDefId, String)> = BTreeMap::new();
        let mut code = BTreeMap::new();
        let written = self
            .written
            .iter()
            .filter(|(name, _)| needed.contains(name))
            .map(|(name, text)| {
                let home = self.families.get(name).and_then(|family| family.home);
                (name, text.as_str(), home)
            })
            .chain(helpers().map(|(name, helper)| (name, helper.program.as_str(), helper.home)));
        for (name, text, home) in written {
            let Some(home) = home else {
                code.insert(name.clone(), text.to_owned());
                continue;
            };
            code.insert(name.clone(), String::new());
            let module = path_named(resolver.tcx, home.to_def_id());
            let (_, gathered) = homed.entry(module).or_insert_with(|| (home, String::new()));
            gathered.push_str(text);
            gathered.push(' ');
        }
        let mut adapters = self.adapting.analysed.clone();
        let mut placed = Vec::new();
        for (home, text) in homed.into_values() {
            match homed_edit(resolver, home, &text) {
                Some(edit) => placed.push(edit),
                None => resolver.error_island(
                    resolver.tcx.def_span(home),
                    format!(
                        "rydshift: the module `{}` has no end the code of its island values can be written at; this is a bug in rydshift",
                        path_named(resolver.tcx, home.to_def_id())
                    ),
                ),
            }
        }
        adapters.place(placed);
        Families {
            code,
            features: needed
                .iter()
                .filter_map(|name| self.features.get(*name))
                .chain(helpers().map(|(_, helper)| &helper.features))
                .flatten()
                .cloned()
                .collect(),
            adapters,
        }
    }

    /// The families the crate was analysed with, whose code the island writes too.
    pub(in crate::resolve) fn injected_families(
        &self,
    ) -> impl Iterator<Item = (&String, &Family<'tcx>)> {
        self.families
            .iter()
            .filter(|(name, _)| self.injected.contains(*name))
    }

    /// The unstable features the code of the families the crate was analysed with uses.
    pub(in crate::resolve) fn kept_features(&self) -> BTreeSet<String> {
        self.injected_families()
            .filter_map(|(name, _)| self.features.get(name))
            .chain(
                self.adapting
                    .helpers
                    .values()
                    .map(|helper| &helper.features),
            )
            .flatten()
            .cloned()
            .collect()
    }
}

/// The edit that writes `text`, the program's code of island values whose home is `home`, at the
/// end of `home` as it is on disk: nothing where it has no end of its own, which what is homed
/// there is refused for before its code is kept.
fn homed_edit(resolver: &Resolver<'_>, home: LocalDefId, text: &str) -> Option<SourceEdit> {
    let tcx: TyCtxt<'_> = resolver.tcx;
    let Place { file, position } =
        crate::resolve::classify::home::place::module_end(tcx, home).ok()?;
    let place = match position {
        Position::Brace(at) | Position::After(at) => {
            adapters::Place::Byte(resolver.byte_on_disk(&file, at))
        }
        Position::End => adapters::Place::End,
        Position::Block(_) | Position::IslandValuesModule | Position::IslandValues => {
            return None;
        }
    };
    Some(SourceEdit {
        file,
        place,
        removed: 0,
        text: homed_module(text),
    })
}
