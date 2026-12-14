//! The stages of a compilation, as types. Each stage is consumed to produce the next, so a
//! back end can only ever be handed modules that resolved completely.
//!
//! ```text
//! Analyzed (rustc's analysis) -> Classified (what each item needs) -> Selected (what is
//! translated) -> Resolved (the Rydshift IR) -> Generated (output files)
//! ```
//!
//! A module with something untranslatable is reported and left out; the other modules go on,
//! and the failure travels with the stages so the build still fails at the end.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::rc::Rc;

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::TyCtxt;
use rustc_span::ErrorGuaranteed;
use rydshift_ir::backend::{Capabilities, Codegen, Diagnostics, Items, OutputFile};
use rydshift_ir::capacity::{CapacityReads, StringCapacity};
use rydshift_ir::island::classification::{Classification, Hosting};
use rydshift_ir::island::home::{IslandHome, has_island_functions};
use rydshift_ir::island::manifest::{IslandBuild, Manifest, Unit};
use rydshift_ir::island::path::Forced;
use rydshift_ir::island::select::select;
use rydshift_ir::island::shim::values::Families;
use rydshift_ir::layout::IdentityEntry;
use rydshift_ir::link::{
    BodyWriter, Failure, ItemKey, ItemPath, LibraryRef, LinkedParts, PortableNeed,
    PortableTemplate, PortableType,
};
use rydshift_ir::symbol::{SpanLocations, SymbolId};
use rydshift_ir::translation::Translation;
use rydshift_ir::{Crate, CrateKind, Origin};

use crate::resolve::Resolver;
use crate::resolve::classify::{ScannedCrate, scan_crate};
use crate::resolve::declared::declare_crate;
use crate::resolve::deferred::Errors;
use crate::resolve::host::Reach;
use crate::resolve::resolution::resolve_crate;
use crate::resolve::spans::SpanTable;

mod reach;
mod reporter;

use reach::{dependency_roots, reaches_dependency_islands};
use reporter::Reporter;

/// A crate rustc has parsed, expanded and type-checked.
pub struct Analyzed<'tcx> {
    tcx: TyCtxt<'tcx>,
    linked: Vec<LinkedParts>,
    origin: Origin,
    errors: Errors,
    /// The items a published translation of the crate does not have.
    absent: BTreeSet<ItemPath>,
    /// What `[translation]` decides of the crate.
    translation: Translation,
    /// Where what the settings name that the crate does not have is kept, where another crate of
    /// its package has its name.
    unnamed: Option<Rc<RefCell<Vec<String>>>>,
    /// The code of the island values the crate is analysed with.
    injected: Families,
    /// What writes out each item's bodies once it is resolved, where the build keeps its IR.
    bodies: Option<BodyWriter>,
}

impl<'tcx> Analyzed<'tcx> {
    /// A crate of the package being built, all of which is translated.
    pub fn new(tcx: TyCtxt<'tcx>) -> Self {
        Analyzed {
            tcx,
            linked: Vec::new(),
            origin: Origin::Package { published: None },
            errors: Errors::Reported,
            absent: BTreeSet::new(),
            translation: Translation::default(),
            unnamed: None,
            injected: Families::default(),
            bodies: None,
        }
    }

    /// A library packaged to publish as `published`: what cannot be translated in it is kept with its items,
    /// which the package does not have, and the rest is generated.
    pub fn packaged(tcx: TyCtxt<'tcx>, published: String) -> Self {
        Analyzed {
            tcx,
            linked: Vec::new(),
            origin: Origin::Package {
                published: Some(published),
            },
            errors: Errors::Deferred,
            absent: BTreeSet::new(),
            translation: Translation::default(),
            unnamed: None,
            injected: Families::default(),
            bodies: None,
        }
    }

    /// A dependency, whose generated code is at `origin`. What cannot be translated in it is
    /// kept with its items, and fails only where something translated reaches it, as do the
    /// items in `absent`, which the published translation of it does not have.
    pub fn dependency(tcx: TyCtxt<'tcx>, origin: Origin, absent: BTreeSet<ItemPath>) -> Self {
        Analyzed {
            tcx,
            linked: Vec::new(),
            origin,
            errors: Errors::Deferred,
            absent,
            translation: Translation::default(),
            unnamed: None,
            injected: Families::default(),
            bodies: None,
        }
    }

    /// The crate reaches into `linked`, the crates it depends on that were analysed in the
    /// build.
    pub fn linking(self, linked: Vec<LinkedParts>) -> Self {
        Analyzed { linked, ..self }
    }

    /// Each item's bodies are written out with `bodies` once it is resolved, so that the session
    /// never holds those of the whole crate.
    pub fn holding(self, bodies: BodyWriter) -> Self {
        Analyzed {
            bodies: Some(bodies),
            ..self
        }
    }

    /// The crate is analysed with `injected`, the code of island values.
    pub fn injecting(self, injected: Families) -> Self {
        Analyzed { injected, ..self }
    }

    /// The crate is translated as `translation` decides.
    pub fn translating(self, translation: Translation) -> Self {
        Analyzed {
            translation,
            ..self
        }
    }

    /// Another crate of its package has the crate's name: what the settings name that this one does
    /// not have is kept in `unnamed`, and is no error of it.
    pub fn sharing_its_name(self, unnamed: Rc<RefCell<Vec<String>>>) -> Self {
        Analyzed {
            unnamed: Some(unnamed),
            ..self
        }
    }

    /// Names every item and finds what each needs that an output language may not express.
    /// Nothing is resolved yet.
    /// What `forced` names is set aside whatever it needs. `capabilities` say what the back end
    /// expresses, and what of the build's islands decides what crosses to them.
    pub fn classify(self, forced: &Forced, capabilities: &Capabilities) -> Classified<'tcx> {
        let (resolver, modules) = declare_crate(
            self.tcx,
            self.linked,
            self.errors,
            self.absent,
            self.translation,
            self.unnamed,
        );
        resolver.analysed_with(self.injected);
        if let Some(bodies) = self.bodies {
            resolver.writing_bodies(bodies);
        }
        let spans_after_declare = resolver.span_count();
        let scanned = scan_crate(&resolver, &modules, forced, capabilities);
        let classification = scanned.finalize(&resolver, &BTreeSet::new());
        Classified {
            resolver,
            modules,
            scanned,
            classification,
            spans_after_declare,
            origin: self.origin,
        }
    }
}

/// A crate whose items are named and whose needs are known. Only `Analyzed::classify` makes
/// one.
pub struct Classified<'tcx> {
    resolver: Resolver<'tcx>,
    modules: Vec<LocalDefId>,
    scanned: ScannedCrate<'tcx>,
    classification: Classification,
    spans_after_declare: usize,
    origin: Origin,
}

impl<'tcx> Classified<'tcx> {
    /// Decides, against what a back end can do, which items are translated. What the back
    /// end can neither express nor set aside is reported at its span. A selection that finds
    /// types whose values stay in the island has the crate classified again with them seeded,
    /// as what crosses to the island is decided by the types whose values stay there, until
    /// one finds none.
    ///
    /// Where an export of the island hands the program island values the crate was not analysed
    /// with, nothing is reported or selected: the program's code of each family the exports need
    /// is answered, which the crate is analysed again with.
    pub fn select(mut self, capabilities: &Capabilities) -> Result<Selected<'tcx>, Families> {
        let selection = loop {
            let selection = select(
                &self.classification,
                capabilities,
                &self.resolver.symbol_table(),
            );
            if selection.seeds.is_empty() {
                break selection;
            }
            let mut seeded = self.classification.seeded.clone();
            seeded.extend(selection.seeds);
            // The configuration's errors were reported by the first classification.
            self.classification = self
                .resolver
                .quietly(|| self.scanned.finalize(&self.resolver, &seeded));
        };
        // Only an export of the island hands the program island values: a build without islands
        // has none.
        let exported: BTreeSet<SymbolId> = selection.islands.keys().copied().collect();
        if let Some(written) = self.resolver.unsettled_island_values(&exported) {
            return Err(written);
        }
        for rejection in &selection.rejections {
            self.resolver.reject(rejection);
        }
        // Nothing a selection hands on names a span, and generated keys are `SpanId`s: those only
        // classification made are discarded, so what is translated reads the same with islands.
        self.resolver.truncate_spans(self.spans_after_declare);
        Ok(Selected {
            resolver: self
                .resolver
                .setting_aside(selection.set_aside, selection.islands, selection.opaque)
                .reaching(Reach {
                    backend: capabilities.name.clone(),
                    hosts: capabilities.hosts.clone(),
                    expresses: capabilities.expresses.clone(),
                    layouts: capabilities.layouts,
                }),
            modules: self.modules,
            island: selection.build,
            instantiated: selection.instantiated.into_iter().collect(),
            island_threads: self.classification.runs_threads(),
            hosts: self.classification.session.hosts,
            origin: self.origin,
        })
    }
}

/// A crate that knows which of its items are translated. Only `Classified::select` makes one.
pub struct Selected<'tcx> {
    resolver: Resolver<'tcx>,
    modules: Vec<LocalDefId>,
    /// How the crate's island is built, when something was set aside for one.
    island: Option<IslandBuild>,
    /// Its generic functions only an island runs, which the crates that name them instantiate.
    instantiated: Vec<SymbolId>,
    /// Whether what it sets aside runs threads, its own or a linked crate's island code.
    island_threads: bool,
    /// Whether the crate's island holds its dependencies' island functions.
    hosts: Hosting,
    origin: Origin,
}

impl<'tcx> Selected<'tcx> {
    /// Builds the IR of what is translated. What has no IR form is reported at its span.
    pub fn resolve(self) -> Resolved<'tcx> {
        let tcx = self.resolver.tcx;
        let payloads = self
            .island
            .as_ref()
            .map_or_else(Vec::new, |built| built.payloads.clone());
        let mut resolution = resolve_crate(self.resolver, &self.modules, self.origin, &payloads);
        // A module whose island function was rejected is left out, and leaves nothing to load.
        let has_functions = has_island_functions(
            resolution
                .krate
                .modules
                .iter()
                .flat_map(|module| &module.items),
        );
        let island = self.island.filter(|_| {
            has_functions
                || (self.hosts == Hosting::Dependencies
                    && reaches_dependency_islands(&resolution.krate))
        });
        if island.is_some() {
            resolution.krate.island = IslandHome::Own;
        } else {
            resolution.krate.island_payloads.clear();
            resolution.krate.island_proofs.clear();
        }
        Resolved {
            tcx,
            bodies: resolution.bodies,
            krate: resolution.krate,
            spans: resolution.spans,
            island,
            island_only: self.instantiated,
            island_threads: self.island_threads,
            failure: resolution.failure,
            keys: resolution.keys,
            failures: resolution.failures,
            absent: resolution.absent,
            needs: resolution.needs,
            requirements: resolution.requirements,
            codec_needs: resolution.codec_needs,
            identity_templates: resolution.identity_templates,
            composed_identities: resolution.composed_identities,
        }
    }
}

/// A crate in the Rydshift IR: every module in it resolved completely. Only
/// `Selected::resolve` makes one.
pub struct Resolved<'tcx> {
    tcx: TyCtxt<'tcx>,
    krate: Crate,
    /// What wrote out its bodies, until the library or the restore finishes it.
    bodies: Option<BodyWriter>,
    spans: SpanTable,
    island: Option<IslandBuild>,
    /// Its generic functions only an island runs, which the crates that name them instantiate.
    island_only: Vec<SymbolId>,
    /// Whether what it sets aside runs threads, its own or a linked crate's island code.
    island_threads: bool,
    failure: Option<ErrorGuaranteed>,
    keys: Vec<(ItemKey, SymbolId)>,
    failures: Vec<Failure>,
    /// The items that cannot be translated, and every item declared in one.
    absent: Vec<ItemPath>,
    /// The types each function and impl needs the layouts of, for the crates that call them.
    needs: Vec<(SymbolId, Vec<PortableNeed>)>,
    /// The types each call of each of its traits' methods hands the layouts of.
    requirements: Vec<(SymbolId, Vec<PortableNeed>)>,
    /// The types each function is handed the message codecs of.
    codec_needs: Vec<(SymbolId, Vec<PortableType>)>,
    /// The composed types of its items' generics whose identities generic code reads.
    identity_templates: Vec<PortableTemplate>,
    /// rustc's identity of each instance of a composed type its own code instantiates.
    composed_identities: Vec<IdentityEntry>,
}

impl Resolved<'_> {
    /// Where each span of the crate is in its source.
    pub fn locations(&self) -> SpanLocations {
        self.spans.locations(self.tcx)
    }

    /// The crate as the crates that link it read it, its spans at `locations`.
    pub fn library<'r>(&'r self, locations: &'r SpanLocations) -> LibraryRef<'r> {
        LibraryRef {
            key: self.krate.key,
            name: &self.krate.name,
            source_files: &self.krate.source_files,
            payload_identities: self.krate.payload_identities.clone(),
            origin: &self.krate.origin,
            decisions: &self.krate.decisions,
            program: &self.krate.program,
            integer_sites: &self.krate.integer_sites,
            target_family: self.krate.target_family,
            table_group: self.krate.table_group,
            links: self.krate.linked.iter().map(|linked| linked.key).collect(),
            modules: &self.krate.modules,
            spans: locations,
            symbols: self.krate.symbols.own(),
            keys: &self.keys,
            failures: &self.failures,
            island_only: &self.island_only,
            island_instances: self.krate.island_instances(),
            island_threads: self.island_threads,
            island: self.island.as_ref(),
            layouts: &self.krate.layouts,
            needs: &self.needs,
            requirements: &self.requirements,
            codec_needs: &self.codec_needs,
            identity_templates: &self.identity_templates,
            composed_identities: &self.composed_identities,
            crossing_closures: &self.krate.crossing_closures,
            plain_values: &self.krate.plain_values,
            closure_instances: &self.krate.closure_instances,
            value_instances: &self.krate.value_instances,
            units: rydshift_ir::reach::units(&self.krate.modules, &self.krate.held),
            capacity: self.krate.capacity,
            digests: rydshift_ir::host::swift::isolation::digests(&self.krate),
            bound: rydshift_ir::host::swift::isolation::bound_types(&self.krate)
                .into_iter()
                .filter(|symbol| symbol.krate == self.krate.key)
                .collect(),
        }
    }

    /// Whether the crate has an island: functions of its own set aside, or of its dependencies.
    /// What wrote out its bodies, for the library to finish.
    pub fn take_bodies(&mut self) -> Option<BodyWriter> {
        self.bodies.take()
    }

    /// Gives its functions back the bodies written out to `directory` as each item resolved,
    /// for its generation.
    pub fn has_island(&self) -> bool {
        self.island.is_some()
    }

    pub fn failures(&self) -> &[Failure] {
        &self.failures
    }

    /// The items that cannot be translated, and every item declared in one.
    pub fn absent_paths(&self) -> &[ItemPath] {
        &self.absent
    }

    /// The items of the dependencies generated after the build that the crate reaches.
    pub fn reached_dependencies(&self) -> BTreeSet<SymbolId> {
        dependency_roots(&self.krate)
    }

    /// Runs a back end over the crate. Strings' capacity is what `program` decided, where the
    /// build decided it for the whole program, and otherwise what the crate's code and the
    /// crates it links read.
    pub fn generate(self, backend: &impl Codegen, program: Option<StringCapacity>) -> Generated {
        let Resolved {
            tcx,
            mut krate,
            spans,
            island,
            failure,
            ..
        } = self;
        let unit = match krate.kind {
            CrateKind::Library => Unit::Library,
            CrateKind::Binary { .. } => Unit::Binary,
        };
        let read = krate
            .linked
            .iter()
            .fold(
                CapacityReads::of(&mut krate.modules).with(krate.held.capacity()),
                |reads, linked| reads.with(linked.capacity),
            )
            .string_capacity();
        let string_capacity = program.map_or(read, |decided| decided.with(read));
        krate.program.string_capacity = string_capacity;
        let name = krate.name.clone();
        let linked = krate.take_linked_locations();
        let reporter = Reporter {
            tcx,
            spans: &spans,
            linked: &linked,
            failure: Cell::new(None),
        };
        let (files, island_file) = match backend.transpile_crate(krate, &reporter, &Items::All) {
            Ok(generated) => (generated.files, Some(generated.island_file)),
            Err(message) => {
                reporter.error_unplaced(message);
                (Vec::new(), None)
            }
        };
        let failure = failure.or(reporter.failure.get());
        let output = files.iter().map(|file| file.path.clone()).collect();
        Generated {
            island: island
                .zip(island_file.clone())
                .map(|(build, artifact)| build.manifest(name, unit, artifact, output)),
            island_file,
            files,
            failure,
            string_capacity,
            read_capacity: read,
        }
    }
}

/// The files a back end produced, and whether any stage reported an error. Only
/// `Resolved::generate` makes one.
pub struct Generated {
    pub files: Vec<OutputFile>,
    /// Where the back end puts the crate's island, when it generated the crate.
    pub island_file: Option<PathBuf>,
    /// The build of the crate's island, when the crate has one.
    pub island: Option<Manifest>,
    pub failure: Option<ErrorGuaranteed>,
    /// What the crate was generated deciding of strings' capacity.
    pub string_capacity: StringCapacity,
    /// What the crate's code and the crates it links say of it, whatever the build decided.
    pub read_capacity: StringCapacity,
}
