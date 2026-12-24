//! The dependencies of a build, generated once every crate of the package is analysed: what the
//! package reaches of each, and whatever that reaches in turn. Code generation reads only the
//! IR the dependencies' sessions kept, so no rustc session is needed here.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use rydshift_ir::LinkedLocations;
use rydshift_ir::backend::{Diagnostics, Items};
use rydshift_ir::island::home::IslandHome;
use rydshift_ir::island::manifest::{Built, Manifest, Unit};
use rydshift_ir::island::reaching::{reaches_island_functions, releases_island_values};
use rydshift_ir::link::read_library;
use rydshift_ir::places::Addressed;
use rydshift_ir::symbol::{CrateKey, Location, SpanId, SpanLocations, SymbolId};

use super::back_end::Plugin;
use super::jobs;
use super::link::{Reach, read_reach};
use crate::pipeline::settled::Told;
use crates::{Crates, assemble_crate, not_kept};

pub(super) mod crates;

/// What generating a build's dependencies did.
pub(super) struct Generated {
    /// Whether anything failed, which is reported.
    pub failed: bool,
    /// What the islands of the package's crates hold of the dependencies.
    pub islands: DependencyIslands,
    /// The types the dependencies keep the places of references to.
    pub addressed: Addressed,
    /// What was reported, a line each.
    reported: Vec<String>,
}

impl Generated {
    /// Reports what generating them did.
    pub(super) fn report(&self) {
        for line in &self.reported {
            eprint!("{line}");
        }
    }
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
                    (library.name, identity),
                    Unit::Library,
                    (PathBuf::new(), Vec::new()),
                    Built::Whole,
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
    addressed: Addressed,
}

/// Generates into `out` what the package's crates, whose reach is in `reach`, reach of the
/// crates kept in `links`, told what the program decides.
pub(super) fn generate(
    links: &Path,
    reach: &Path,
    out: &Path,
    backend: &Plugin,
    told: &Told,
) -> Result<Generated, String> {
    let reaches = read_reach(reach)?;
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
    let outcomes = generate_all(links, out, backend, told, program.as_ref(), &tasks)?;
    let mut failed = false;
    let mut islands = DependencyIslands::default();
    let mut with_islands: BTreeMap<CrateKey, String> = BTreeMap::new();
    for (key, manifest) in published_islands(links, &reaches)? {
        with_islands.insert(key, manifest.identity.clone());
        islands.manifests.push(manifest);
    }
    let mut addressed = told.addressed.clone();
    let mut reported = Vec::new();
    for outcome in outcomes {
        reported.extend(outcome.diagnostics);
        addressed = addressed.joined(&outcome.addressed);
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
    Ok(Generated {
        failed,
        islands,
        addressed,
        reported,
    })
}

/// Transpiles all reached dependencies using persistent plugin workers (in parallel when more than
/// one dependency is reached), returning outcomes in deterministic `tasks` order.
fn generate_all(
    links: &Path,
    out: &Path,
    backend: &Plugin,
    told: &Told,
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
                told,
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
                        told,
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
    told: &Told,
    program: Option<&PathBuf>,
    key: CrateKey,
    items: &BTreeSet<SymbolId>,
) -> Result<DependencyOutcome, String> {
    let (mut krate, locations, built) = assemble_crate(links, key)?;
    krate.program.string_capacity = told.string_capacity;
    krate.addressed = told.addressed.clone();
    let reaches_island =
        reaches_island_functions(krate.modules.iter().flat_map(|module| &module.items), items);
    // A crate that lets go of values the island holds calls into it to drop them, so it loads
    // the program's island, though it compiles no island function of its own into it.
    let loads_island = reaches_island
        || releases_island_values(krate.modules.iter().flat_map(|module| &module.items), items);
    if let (true, Some(program)) = (loads_island, program) {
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
    let (files, addressed) = match backend.transpile_crate_in(
        session,
        krate,
        &reporter,
        &Items::Reached(items.clone()),
        Some(out),
    ) {
        Ok(generated) => (generated.files, generated.addressed),
        Err(message) => {
            reporter.error_unplaced(message);
            (Vec::new(), Addressed::default())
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
            addressed,
        });
    }
    let output: Vec<PathBuf> = files.into_iter().map(|file| file.path).collect();
    // A crate the program only lets go of island values of compiles only the exports that drop
    // them into the island.
    let exports = match (reaches_island, loads_island) {
        (true, _) => Some(Built::Whole),
        (false, true) => Some(Built::Releasing),
        (false, false) => None,
    };
    let manifest = match (exports, built) {
        (Some(exports), Some(build)) => Some(build.manifest(
            (name, identity.clone()),
            Unit::Library,
            (PathBuf::new(), output),
            exports,
        )),
        (None, _) | (_, None) => None,
    };
    Ok(DependencyOutcome {
        key,
        identity,
        failed: false,
        diagnostics,
        manifest,
        addressed,
    })
}

/// Where the program's island is, which a dependency's island functions are compiled into: the
/// library's, or else the binary's, which a binary claims before anything loads an island.
fn program_island(reaches: &[Reach]) -> Option<PathBuf> {
    let library = reaches.iter().find(|reach| reach.unit == Unit::Library);
    library.or_else(|| reaches.first())?.island_file.clone()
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
