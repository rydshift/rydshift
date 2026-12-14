//! The dependencies of a build, generated once every crate of the package is analysed: what the
//! package reaches of each, and whatever that reaches in turn. Code generation reads only the
//! IR the dependencies' sessions kept, so no rustc session is needed here.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use rydshift_ir::backend::{Diagnostics, Items};
use rydshift_ir::capacity::StringCapacity;
use rydshift_ir::island::home::{IslandHome, reaches_island_functions};
use rydshift_ir::island::manifest::{IslandBuild, Manifest, Unit};
use rydshift_ir::link::{Library, read_crate_declarations, read_library};
use rydshift_ir::reach::{UnitIndex, instance_uses, reach_from};
use rydshift_ir::symbol::{CrateKey, Location, SpanId, SpanLocations, SymbolId, SymbolTable};
use rydshift_ir::{Crate, CrateKind, LinkedLocations, Origin};

use super::back_end::Plugin;
use super::jobs;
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
    /// For each crate of the package, the dependencies its island holds, by the identity of each.
    pub held: BTreeMap<(Unit, String), BTreeSet<String>>,
}

/// How the island functions of each published translation the package's crates link are compiled
/// into their islands, by its key.
fn published_islands(
    links: &Path,
    reaches: &[Reach],
) -> Result<BTreeMap<CrateKey, Manifest>, String> {
    let keys: BTreeSet<CrateKey> = reaches
        .iter()
        .flat_map(|reach| reach.published_islands.iter().copied())
        .collect();
    let mut manifests = BTreeMap::new();
    for key in keys {
        let library = read_library(links, key)?.ok_or_else(|| not_kept(key))?;
        if let Some(build) = library.island_build()? {
            let identity = library.origin.identity(&library.name);
            manifests.insert(
                key,
                build.manifest(
                    library.name,
                    identity,
                    Unit::Library,
                    PathBuf::new(),
                    Vec::new(),
                ),
            );
        }
    }
    Ok(manifests)
}

/// What the islands of a package hold of the published translations it links, where nothing is
/// generated of its dependencies.
pub(super) fn published(links: &Path, reach: &Path) -> Result<DependencyIslands, String> {
    let reaches = read_reach(reach)?;
    let manifests = published_islands(links, &reaches)?;
    let mut islands = DependencyIslands::default();
    for reach in reaches {
        let held = reach
            .published_islands
            .iter()
            .filter_map(|key| manifests.get(key))
            .map(|manifest| manifest.identity.clone())
            .collect();
        islands.held.insert((reach.unit, reach.crate_name), held);
    }
    islands.manifests = manifests.into_values().collect();
    Ok(islands)
}

/// The outcome of generating one reached dependency crate.
struct DependencyOutcome {
    key: CrateKey,
    identity: String,
    failed: bool,
    diagnostics: Vec<String>,
    manifest: Option<Manifest>,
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
            own.keys()
                .copied()
                .chain(crate_reach.published_islands.iter().copied())
                .collect(),
        ));
        for (key, items) in own {
            reached.entry(key).or_default().extend(items);
        }
    }
    let program = program_island(&reaches);
    let tasks: Vec<(CrateKey, BTreeSet<SymbolId>)> = reached.into_iter().collect();
    let outcomes = generate_all(
        links,
        out,
        backend,
        string_capacity,
        program.as_ref(),
        &tasks,
    )?;
    let mut failed = false;
    let mut islands = DependencyIslands::default();
    let mut with_islands: BTreeMap<CrateKey, String> = BTreeMap::new();
    for (key, manifest) in published_islands(links, &reaches)? {
        with_islands.insert(key, manifest.identity.clone());
        islands.manifests.push(manifest);
    }
    for outcome in outcomes {
        for line in outcome.diagnostics {
            eprint!("{line}");
        }
        if outcome.failed {
            failed = true;
            continue;
        }
        if let Some(manifest) = outcome.manifest {
            with_islands.insert(outcome.key, outcome.identity);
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

/// Transpiles all reached dependencies using persistent plugin workers (in parallel when more than
/// one dependency is reached), returning outcomes in deterministic `tasks` order.
fn generate_all(
    links: &Path,
    out: &Path,
    backend: &Plugin,
    string_capacity: StringCapacity,
    program: Option<&PathBuf>,
    tasks: &[(CrateKey, BTreeSet<SymbolId>)],
) -> Result<Vec<DependencyOutcome>, String> {
    if tasks.is_empty() {
        return Ok(Vec::new());
    }
    if tasks.len() == 1 {
        let mut session = backend.session()?;
        let mut outcomes = Vec::with_capacity(1);
        for (key, items) in tasks {
            outcomes.push(generate_one(
                links,
                out,
                backend,
                &mut session,
                string_capacity,
                program,
                *key,
                items,
            )?);
        }
        return Ok(outcomes);
    }
    let workers = jobs::jobs()?.get().min(tasks.len());
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Result<DependencyOutcome, String>>>> =
        Mutex::new((0..tasks.len()).map(|_| None).collect());
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for _ in 0..workers {
            handles.push(scope.spawn(|| -> Result<(), String> {
                let mut session = backend.session()?;
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some((key, items)) = tasks.get(index) else {
                        break;
                    };
                    let outcome = generate_one(
                        links,
                        out,
                        backend,
                        &mut session,
                        string_capacity,
                        program,
                        *key,
                        items,
                    );
                    let mut guard = results
                        .lock()
                        .map_err(|error| format!("worker state was poisoned: {error}"))?;
                    if let Some(slot) = guard.get_mut(index) {
                        *slot = Some(outcome);
                    }
                }
                Ok(())
            }));
        }
        for handle in handles {
            match handle.join() {
                Ok(Ok(())) => {}
                Ok(Err(error)) => return Err(error),
                Err(_) => return Err("the back end's thread panicked".to_owned()),
            }
        }
        Ok(())
    })?;
    let slots = results
        .into_inner()
        .map_err(|error| format!("worker state was poisoned: {error}"))?;
    let mut outcomes = Vec::with_capacity(tasks.len());
    for slot in slots {
        let outcome = slot.ok_or_else(|| "the back end's thread panicked".to_owned())??;
        outcomes.push(outcome);
    }
    Ok(outcomes)
}

#[expect(
    clippy::too_many_arguments,
    reason = "dependency transpilation carries the build context and reusable plugin session"
)]
fn generate_one(
    links: &Path,
    out: &Path,
    backend: &Plugin,
    session: &mut rydshift_ir::plugin::PluginSession,
    string_capacity: StringCapacity,
    program: Option<&PathBuf>,
    key: CrateKey,
    items: &BTreeSet<SymbolId>,
) -> Result<DependencyOutcome, String> {
    let (mut krate, locations, built) = assemble_crate(links, key)?;
    krate.program.string_capacity = string_capacity;
    let reaches_island =
        reaches_island_functions(krate.modules.iter().flat_map(|module| &module.items), items);
    if let (true, Some(program)) = (reaches_island, program) {
        krate.island = IslandHome::Program(program.clone());
    }
    let name = krate.name.clone();
    let identity = krate.origin.identity(&name);
    let linked = krate.take_linked_locations();
    let reporter = Buffered {
        key,
        locations: &locations,
        linked: &linked,
        failed: Cell::new(false),
        lines: RefCell::new(Vec::new()),
    };
    let files = match backend.transpile_crate_in(
        session,
        krate,
        &reporter,
        &Items::Reached(items.clone()),
        Some(out),
    ) {
        Ok(generated) => generated.files,
        Err(message) => {
            reporter.error_unplaced(message);
            Vec::new()
        }
    };
    let failed = reporter.failed.get();
    let diagnostics = reporter.lines.into_inner();
    if failed {
        return Ok(DependencyOutcome {
            key,
            identity,
            failed: true,
            diagnostics,
            manifest: None,
        });
    }
    let output: Vec<PathBuf> = files.into_iter().map(|file| file.path).collect();
    let manifest = if let (true, Some(build)) = (reaches_island, built) {
        Some(build.manifest(
            name,
            identity.clone(),
            Unit::Library,
            PathBuf::new(),
            output,
        ))
    } else {
        None
    };
    Ok(DependencyOutcome {
        key,
        identity,
        failed: false,
        diagnostics,
        manifest,
    })
}

/// Where the program's island is, which a dependency's island functions are compiled into: the
/// library's, or else the binary's, which a binary claims before anything loads an island.
fn program_island(reaches: &[Reach]) -> Option<PathBuf> {
    let library = reaches.iter().find(|reach| reach.unit == Unit::Library);
    library.or_else(|| reaches.first())?.island_file.clone()
}

/// A dependency as a crate of its own, where its spans are, and how its island is built.
type Assembled = (Crate, SpanLocations, Option<IslandBuild>);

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
}

/// The dependency `key` as a crate of its own, with the crates it links, where its spans are, and
/// how its island is built when it has one.
fn assemble_crate(links: &Path, key: CrateKey) -> Result<Assembled, String> {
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

/// That the session of the crate `key`, which the build reaches, kept no IR of it.
fn not_kept(key: CrateKey) -> String {
    format!(
        "rydshift: the IR of the crate {:016x}, which the build reaches, was not kept; this is a bug in rydshift",
        key.0
    )
}

/// Collects a back end's diagnostics at the dependency's kept source locations for deterministic
/// reporting across parallel workers.
struct Buffered<'krate> {
    key: CrateKey,
    locations: &'krate SpanLocations,
    linked: &'krate LinkedLocations,
    failed: Cell<bool>,
    lines: RefCell<Vec<String>>,
}

impl Buffered<'_> {
    fn location(&self, span: SpanId) -> Option<Location> {
        if span.krate == self.key {
            return self.locations.get(span.index);
        }
        self.linked.get(span)
    }
}

impl Diagnostics for Buffered<'_> {
    fn error(&self, span: SpanId, message: String) {
        self.failed.set(true);
        let line = match self.location(span) {
            Some(location) => format!("error: {message}\n  --> {location}\n\n"),
            None => format!("error: {message}\n\n"),
        };
        self.lines.borrow_mut().push(line);
    }

    fn error_unplaced(&self, message: String) {
        self.failed.set(true);
        self.lines
            .borrow_mut()
            .push(format!("error: {message}\n\n"));
    }

    fn note(&self, span: SpanId, message: String) {
        let line = match self.location(span) {
            Some(location) => format!("note: {message}\n  --> {location}\n\n"),
            None => format!("note: {message}\n\n"),
        };
        self.lines.borrow_mut().push(line);
    }
}
