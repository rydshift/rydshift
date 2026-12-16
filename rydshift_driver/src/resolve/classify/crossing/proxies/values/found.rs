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
use rydshift_ir::island::shim::values::Families;
use rydshift_ir::symbol::SymbolId;

use super::super::adapters::Adapting;
use super::Family;
use super::visible::Visible;
use super::written::{self, ValueFunction};
use crate::resolve::Resolver;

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
    /// The paths the code names items by, found as the first family is.
    pub(in crate::resolve) visible: Option<Visible>,
    /// The functions of the crate that cross by an adapter, and what those stand on.
    pub(in crate::resolve) adapting: Adapting,
}

impl<'tcx> IslandValues<'tcx> {
    /// Keeps `family` and its code, or why it has none.
    pub(in super::super) fn found(
        &mut self,
        resolver: &Resolver<'tcx>,
        family: Family<'tcx>,
        finder: Option<SymbolId>,
    ) -> Result<(), UnproxiedMethod> {
        let name = family.root().to_owned();
        self.finders.entry(name.clone()).or_default().extend(finder);
        if self.families.contains_key(&name) {
            return Ok(());
        }
        let visible = self
            .visible
            .get_or_insert_with(|| Visible::of(resolver.tcx));
        let (text, functions, features) =
            written::program(resolver, &family, visible, &self.injected_features)?;
        let text = visible.renamed(&text);
        self.features.insert(name.clone(), features);
        for function in functions {
            self.functions
                .insert(function.name.clone(), (name.clone(), function));
        }
        self.written.insert(name.clone(), text);
        self.families.insert(name, family);
        Ok(())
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

    /// Whether the crate was analysed with all it needs where `exported` are the island's exports.
    pub(in crate::resolve) fn settled(&self, exported: &BTreeSet<SymbolId>) -> bool {
        self.needed(exported)
            .iter()
            .all(|name| self.injected.contains(*name))
    }

    /// What the crate is analysed with again: the program's code of all it needs, and the adapters
    /// found so far.
    pub(in crate::resolve) fn analysed_next(&self, exported: &BTreeSet<SymbolId>) -> Families {
        let needed = self.needed(exported);
        let helpers = || {
            self.adapting
                .helpers
                .iter()
                .filter(|(name, _)| needed.contains(name))
        };
        Families {
            code: self
                .written
                .iter()
                .filter(|(name, _)| needed.contains(name))
                .map(|(name, text)| (name.clone(), text.clone()))
                .chain(helpers().map(|(name, helper)| (name.clone(), helper.program.clone())))
                .collect(),
            features: needed
                .iter()
                .filter_map(|name| self.features.get(*name))
                .chain(helpers().map(|(_, helper)| &helper.features))
                .flatten()
                .cloned()
                .collect(),
            adapters: self.adapting.analysed.clone(),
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
