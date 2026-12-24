//! The last two stages: a crate in the IR, and what a back end generated of it.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::PathBuf;

use rustc_middle::ty::TyCtxt;
use rustc_span::ErrorGuaranteed;
use rydshift_ir::backend::{Codegen, Diagnostics, Items, OutputFile};
use rydshift_ir::capacity::CapacityReads;
use rydshift_ir::island::manifest::{Built, IslandBuild, Manifest, Unit};
use rydshift_ir::layout::IdentityEntry;
use rydshift_ir::link::{
    BodyWriter, Failure, ItemKey, ItemPath, LibraryRef, PortableNeed, PortableTemplate,
    PortableType,
};
use rydshift_ir::places::{Addressed, Asked};
use rydshift_ir::symbol::{CrateKey, SpanLocations, SymbolId};
use rydshift_ir::{Crate, CrateKind};

use super::reach::dependency_roots;
use super::reporter::Reporter;
use super::settled::{Found, Told};
use crate::resolve::spans::SpanTable;

/// A crate in the Rydshift IR: every module in it resolved completely. Only
/// `Selected::resolve` makes one.
pub struct Resolved<'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) krate: Crate,
    /// What wrote out its bodies, until the library or the restore finishes it.
    pub(super) bodies: Option<BodyWriter>,
    pub(super) spans: SpanTable,
    pub(super) island: Option<IslandBuild>,
    /// Its generic functions only an island runs, which the crates that name them instantiate.
    pub(super) island_only: Vec<SymbolId>,
    /// Whether what it sets aside runs threads, its own or a linked crate's island code.
    pub(super) island_threads: bool,
    /// Whether its code, or a linked crate's, makes a raw pointer or writes one with `{:p}`.
    pub(super) makes_addresses: bool,
    pub(super) failure: Option<ErrorGuaranteed>,
    pub(super) keys: Vec<(ItemKey, SymbolId)>,
    pub(super) failures: Vec<Failure>,
    /// The items that cannot be translated, and every item declared in one.
    pub(super) absent: Vec<ItemPath>,
    /// The types each function and impl needs the layouts of, for the crates that call them.
    pub(super) needs: Vec<(SymbolId, Vec<PortableNeed>)>,
    /// The types each call of each of its traits' methods hands the layouts of.
    pub(super) requirements: Vec<(SymbolId, Vec<PortableNeed>)>,
    /// The types each function is handed the message codecs of.
    pub(super) codec_needs: Vec<(SymbolId, Vec<PortableType>)>,
    /// The composed types of its items' generics whose identities generic code reads.
    pub(super) identity_templates: Vec<PortableTemplate>,
    /// rustc's identity of each instance of a composed type its own code instantiates.
    pub(super) composed_identities: Vec<IdentityEntry>,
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
            makes_addresses: self.makes_addresses,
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
            units: rydshift_ir::reach::units(
                &self.krate.modules,
                &self.krate.held,
                &self.krate.island_objects,
            ),
            capacity: self.krate.capacity,
            digests: rydshift_ir::host::swift::isolation::digests(&self.krate),
            bound: rydshift_ir::host::swift::isolation::bound_types(&self.krate)
                .into_iter()
                .filter(|symbol| symbol.krate == self.krate.key)
                .collect(),
        }
    }

    /// What wrote out its bodies, for the library to finish.
    pub fn take_bodies(&mut self) -> Option<BodyWriter> {
        self.bodies.take()
    }

    /// Whether the crate has an island: functions of its own set aside, or of its dependencies.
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

    /// The crates it links.
    pub fn linked(&self) -> Vec<CrateKey> {
        self.krate.linked.iter().map(|linked| linked.key).collect()
    }

    /// The published translations with island functions the crate links, which its island holds.
    pub fn published_islands(&self) -> Vec<CrateKey> {
        self.krate
            .linked
            .iter()
            .filter(|linked| linked.holds_published_island())
            .map(|linked| linked.key)
            .collect()
    }

    /// Runs a back end over the crate, told what the program's crates were found to decide. Strings'
    /// capacity is that and what the crate's code and the crates it links read.
    pub fn generate(self, backend: &impl Codegen, told: &Told) -> Generated {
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
        let string_capacity = told.string_capacity.with(read);
        krate.program.string_capacity = string_capacity;
        krate.addressed = told.addressed.clone();
        let name = krate.name.clone();
        let identity = krate.origin.identity(&name);
        let linked = krate.take_linked_locations();
        let reporter = Reporter {
            tcx,
            spans: &spans,
            linked: &linked,
            failure: Cell::new(None),
        };
        let (files, island_file, addressed, asked) =
            match backend.transpile_crate(krate, &reporter, &Items::All) {
                Ok(generated) => (
                    generated.files,
                    Some(generated.island_file),
                    generated.addressed,
                    generated.asked,
                ),
                Err(message) => {
                    reporter.error_unplaced(message);
                    (Vec::new(), None, Addressed::default(), Asked::default())
                }
            };
        let failure = failure.or(reporter.failure.get());
        let output = files.iter().map(|file| file.path.clone()).collect();
        Generated {
            island: island.zip(island_file.clone()).map(|(build, artifact)| {
                build.manifest((name, identity), unit, (artifact, output), Built::Whole)
            }),
            island_file,
            files,
            failure,
            found: Found {
                string_capacity,
                read_capacity: read,
                addressed,
                asked,
            },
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
    pub found: Found,
}
