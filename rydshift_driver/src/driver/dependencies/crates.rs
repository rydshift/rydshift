//! The crates of a build, read from the IR their sessions kept, and what a build reaches of each.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rydshift_ir::island::home::IslandHome;
use rydshift_ir::island::manifest::IslandBuild;
use rydshift_ir::link::{Library, read_crate_declarations, read_library};
use rydshift_ir::reach::{UnitIndex, instance_uses, reach_from};
use rydshift_ir::symbol::{CrateKey, SpanLocations, SymbolId, SymbolTable};
use rydshift_ir::{Crate, CrateKind, Origin};

/// A dependency as a crate of its own, where its spans are, and how its island is built.
pub(super) type Assembled = (Crate, SpanLocations, Option<IslandBuild>);

/// The crates of the build, read from their link files as they are needed.
pub(super) struct Crates<'path> {
    pub(super) links: &'path Path,
    pub(super) libraries: BTreeMap<CrateKey, Indexed>,
}

/// A crate's IR, and the units it is reached by.
pub(super) struct Indexed {
    pub(super) library: Library,
    pub(super) units: UnitIndex<'static>,
}

impl Crates<'_> {
    pub(super) fn library(&mut self, key: CrateKey) -> Result<&Indexed, String> {
        if !self.libraries.contains_key(&key) {
            let mut library = read_library(self.links, key)?.ok_or_else(|| not_kept(key))?;
            let units = UnitIndex::of(Cow::Owned(std::mem::take(&mut library.units)));
            self.libraries.insert(key, Indexed { library, units });
        }
        self.libraries.get(&key).ok_or_else(|| not_kept(key))
    }

    /// The items of each dependency generated in the build that `roots` reach.
    pub(super) fn reach(
        &mut self,
        roots: BTreeSet<SymbolId>,
    ) -> Result<BTreeMap<CrateKey, BTreeSet<SymbolId>>, String> {
        let units = reach_from(roots, |symbol| {
            let indexed = self.library(symbol.krate)?;
            if !matches!(indexed.library.origin, Origin::Dependency { .. }) {
                return Ok(None);
            }
            let Some(unit) = indexed.units.unit(symbol) else {
                // Every item a session reaches of a dependency resolved there: one that did
                // not is a failure, and the item that reaches it failed with it.
                return Err(format!(
                    "rydshift: an item of `{}` the build reaches is not in its IR; this is a bug in rydshift: {symbol:?}",
                    indexed.library.name
                ));
            };
            // What the dependency registers of the instances it makes of the unit is reached
            // with it.
            let registered = instance_uses(
                &indexed.library.closure_instances,
                &indexed.library.value_instances,
                &unit.declared,
            );
            Ok(Some((
                unit.symbol,
                unit.uses.iter().copied().chain(registered).collect(),
            )))
        })?;
        let mut reached: BTreeMap<CrateKey, BTreeSet<SymbolId>> = BTreeMap::new();
        for unit in units {
            reached.entry(unit.krate).or_default().insert(unit);
        }
        Ok(reached)
    }
}

/// The dependency `key` as a crate of its own, with the crates it links, where its spans are, and
/// how its island is built when it has one.
pub(in crate::driver) fn assemble_crate(links: &Path, key: CrateKey) -> Result<Assembled, String> {
    let (own, modules) = read_crate_declarations(links, key)?.ok_or_else(|| not_kept(key))?;
    let mut symbols = SymbolTable::new(key);
    let mut linked = Vec::with_capacity(own.links.len());
    for link in &own.links {
        let library = read_library(links, *link)?.ok_or_else(|| not_kept(*link))?;
        let parts = library.into_linked()?;
        symbols.link(parts.linked.key, parts.symbols);
        linked.push(parts.linked);
    }
    let name = own.name.clone();
    let source_files = own.source_files.clone();
    let payload_identities = own.payload_identities.clone();
    let origin = own.origin.clone();
    let decisions = own.decisions.clone();
    let program = own.program.clone();
    let integer_sites = own.integer_sites.clone();
    let target_family = own.target_family;
    let table_group = own.table_group;
    let built = own.island_build()?;
    let parts = own.into_linked()?;
    symbols.link(key, parts.symbols);
    let krate = Crate {
        name,
        key,
        source_files,
        std_source: None,
        payload_identities,
        composed_identities: Vec::new(),
        origin,
        island: IslandHome::None,
        island_payloads: Vec::new(),
        island_proofs: Vec::new(),
        island_objects: Vec::new(),
        kind: CrateKind::Library,
        decisions,
        program,
        integer_sites,
        target_family,
        table_group,
        modules,
        capacity: parts.linked.capacity,
        held: rydshift_ir::held::HeldItems::default(),
        linked,
        addressed: rydshift_ir::places::Addressed::default(),
        symbols,
        layouts: parts.linked.layouts,
        crossing_closures: parts.linked.crossing_closures,
        plain_values: parts.linked.plain_values,
        closure_instances: parts.linked.closure_instances,
        value_instances: parts.linked.value_instances,
        linked_closure_instances: Vec::new(),
        linked_value_instances: Vec::new(),
    };
    Ok((krate, parts.linked.spans, built))
}

/// That the session of the crate `key`, which the build reaches, kept no IR of it.
pub(in crate::driver) fn not_kept(key: CrateKey) -> String {
    format!(
        "rydshift: the IR of the crate {:016x}, which the build reaches, was not kept; this is a bug in rydshift",
        key.0
    )
}
