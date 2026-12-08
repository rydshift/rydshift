//! The dependencies of a build, generated once every crate of the package is analysed: what the
//! package reaches of each, and whatever that reaches in turn. Code generation reads only the
//! IR the dependencies' sessions kept, so no rustc session is needed here.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rydshift_ir::backend::{Codegen, Diagnostics, Items};
use rydshift_ir::capacity::StringCapacity;
use rydshift_ir::island::home::{IslandHome, reaches_island_functions};
use rydshift_ir::island::manifest::{IslandBuild, Manifest, Unit};
use rydshift_ir::link::{Library, read_crate, read_library};
use rydshift_ir::reach::{UnitIndex, instance_uses, reach_from};
use rydshift_ir::symbol::{CrateKey, Location, SpanId, SymbolId, SymbolTable};
use rydshift_ir::{Crate, CrateKind, LinkedLocations, Origin};

use super::back_end::Plugin;
use super::link::{Reach, read_reach};

/// What generating a build's dependencies did.
pub(super) struct Generated {
    /// Whether anything failed, which was reported.
    pub failed: bool,
    /// What the islands of the package's crates hold of the dependencies.
    pub islands: DependencyIslands,
}

/// The dependencies whose island functions the package reaches, which are compiled into the
/// islands of the package's crates: a program has one island.
#[derive(Default)]
pub(super) struct DependencyIslands {
    /// How each such dependency's island functions are compiled.
    pub manifests: Vec<Manifest>,
    /// For each crate of the package, the dependencies its island holds, by crate name.
    pub held: BTreeMap<(Unit, String), BTreeSet<String>>,
}

/// Generates into `out` what the package's crates, whose reach is in `reach`, reach of the
/// crates kept in `links`.
pub(super) fn generate(
    links: &Path,
    reach: &Path,
    out: &Path,
    backend: &Plugin,
) -> Result<Generated, String> {
    let reaches = read_reach(reach)?;
    let string_capacity = reaches
        .iter()
        .fold(StringCapacity::Unobserved, |decided, crate_reach| {
            decided.with(crate_reach.string_capacity)
        });
    let mut crates = Crates {
        links,
        libraries: BTreeMap::new(),
    };
    let mut reached: BTreeMap<CrateKey, BTreeSet<SymbolId>> = BTreeMap::new();
    let mut crates_of: Vec<(Unit, String, BTreeSet<CrateKey>)> = Vec::new();
    for crate_reach in &reaches {
        let own = crates.reach(crate_reach.symbols.iter().copied().collect())?;
        crates_of.push((
            crate_reach.unit,
            crate_reach.crate_name.clone(),
            own.keys().copied().collect(),
        ));
        for (key, items) in own {
            reached.entry(key).or_default().extend(items);
        }
    }
    let program = program_island(&reaches);
    let mut failed = false;
    let mut islands = DependencyIslands::default();
    let mut with_islands: BTreeMap<CrateKey, String> = BTreeMap::new();
    for (key, items) in &reached {
        let (mut krate, locations, built) = crates.assemble(*key)?;
        krate.program.string_capacity = string_capacity;
        let reaches_island =
            reaches_island_functions(krate.modules.iter().flat_map(|module| &module.items), items);
        if let (true, Some(program)) = (reaches_island, &program) {
            krate.island = IslandHome::Program(program.clone());
        }
        let name = krate.name.clone();
        let linked = krate.take_linked_locations();
        let reporter = Printed {
            key: *key,
            locations: &locations,
            linked: &linked,
            failed: Cell::new(false),
        };
        let files = match backend.transpile_crate(krate, &reporter, &Items::Reached(items.clone()))
        {
            Ok(generated) => generated.files,
            Err(message) => {
                reporter.error_unplaced(message);
                Vec::new()
            }
        };
        // A dependency that could not be generated is not written: what was would be part of it.
        if reporter.failed.get() {
            failed = true;
            continue;
        }
        let mut output = Vec::with_capacity(files.len());
        for file in files {
            let path = out.join(&file.path);
            path.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(&path, file.code))
                .map_err(|error| format!("rydshift: cannot write {}: {error}", path.display()))?;
            output.push(file.path);
        }
        if let (true, Some(build)) = (reaches_island, built) {
            with_islands.insert(*key, name.clone());
            let manifest = build.manifest(name, Unit::Library, PathBuf::new(), output);
            islands.manifests.push(manifest);
        }
    }
    // A crate's island holds the dependencies it reaches whose island functions are reached; a
    // binary's holds its library's too, since it holds its library.
    let held_of = |crates: &BTreeSet<CrateKey>| -> BTreeSet<String> {
        crates
            .iter()
            .filter_map(|key| with_islands.get(key).cloned())
            .collect()
    };
    let library: BTreeSet<String> = crates_of
        .iter()
        .filter(|(unit, _, _)| *unit == Unit::Library)
        .flat_map(|(_, _, crates)| held_of(crates))
        .collect();
    for (unit, name, crates) in &crates_of {
        let mut held = held_of(crates);
        if *unit == Unit::Binary {
            held.extend(library.iter().cloned());
        }
        islands.held.insert((*unit, name.clone()), held);
    }
    Ok(Generated { failed, islands })
}

/// Where the program's island is, which a dependency's island functions are compiled into: the
/// library's, or else the binary's, which a binary claims before anything loads an island.
fn program_island(reaches: &[Reach]) -> Option<PathBuf> {
    let library = reaches.iter().find(|reach| reach.unit == Unit::Library);
    library.or_else(|| reaches.first())?.island_file.clone()
}

/// A dependency as a crate of its own, where its spans are, and how its island is built.
type Assembled = (Crate, Vec<Location>, Option<IslandBuild>);

/// The crates of the build, read from their link files as they are needed.
struct Crates<'path> {
    links: &'path Path,
    libraries: BTreeMap<CrateKey, Indexed>,
}

/// A crate's IR, and the units it is reached by.
struct Indexed {
    library: Library,
    units: UnitIndex<'static>,
}

impl Crates<'_> {
    fn library(&mut self, key: CrateKey) -> Result<&Indexed, String> {
        if !self.libraries.contains_key(&key) {
            let mut library = read_library(self.links, key)?.ok_or_else(|| not_kept(key))?;
            let units = UnitIndex::of(Cow::Owned(std::mem::take(&mut library.units)));
            self.libraries.insert(key, Indexed { library, units });
        }
        self.libraries.get(&key).ok_or_else(|| not_kept(key))
    }

    /// The items of each dependency generated in the build that `roots` reach.
    fn reach(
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

    /// The dependency `key` as a crate of its own, with the crates it links, where its spans
    /// are, and how its island is built when it has one.
    fn assemble(&self, key: CrateKey) -> Result<Assembled, String> {
        let (own, modules) = read_crate(self.links, key)?.ok_or_else(|| not_kept(key))?;
        let mut symbols = SymbolTable::new(key);
        let mut linked = Vec::with_capacity(own.links.len());
        for link in &own.links {
            let library = read_library(self.links, *link)?.ok_or_else(|| not_kept(*link))?;
            let parts = library.into_linked()?;
            // A back end names the items of a crate it links by all of them.
            parts.linked.items.load()?;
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
        let built = own.island.clone();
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
}

/// That the session of the crate `key`, which the build reaches, kept no IR of it.
fn not_kept(key: CrateKey) -> String {
    format!(
        "rydshift: the IR of the crate {:016x}, which the build reaches, was not kept; this is a bug in rydshift",
        key.0
    )
}

/// Reports a back end's errors at the source locations the dependency's session kept.
struct Printed<'krate> {
    /// The crate generated.
    key: CrateKey,
    /// Where each of the crate's own spans is.
    locations: &'krate [Location],
    /// Where the spans of the crates it links are.
    linked: &'krate LinkedLocations,
    failed: Cell<bool>,
}

impl Printed<'_> {
    fn location(&self, span: SpanId) -> Option<&Location> {
        if span.krate == self.key {
            return self.locations.get(span.index);
        }
        self.linked.get(span)
    }
}

impl Diagnostics for Printed<'_> {
    fn error(&self, span: SpanId, message: String) {
        self.failed.set(true);
        match self.location(span) {
            Some(location) => eprintln!("error: {message}\n  --> {location}\n"),
            None => eprintln!("error: {message}\n"),
        }
    }

    fn error_unplaced(&self, message: String) {
        self.failed.set(true);
        eprintln!("error: {message}\n");
    }

    fn note(&self, span: SpanId, message: String) {
        match self.location(span) {
            Some(location) => eprintln!("note: {message}\n  --> {location}\n"),
            None => eprintln!("note: {message}\n"),
        }
    }
}
