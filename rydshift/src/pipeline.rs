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

use std::cell::Cell;

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::TyCtxt;
use rustc_span::ErrorGuaranteed;

use crate::codegen::traits::{Backend, Capabilities, Diagnostics, OutputFile};
use crate::ir::symbol::{SpanId, SymbolId};
use crate::ir::{Crate, CrateKind};
use crate::island::classification::Classification;
use crate::island::manifest::{IslandBuild, Manifest, Unit};
use crate::island::path::Forced;
use crate::island::select::select;
use crate::link::{ItemKey, Library, LibraryRef};
use crate::resolve::classify::classify;
use crate::resolve::{Resolver, SpanTable, declare_crate, resolve_crate};

/// A crate rustc has parsed, expanded and type-checked.
pub struct Analyzed<'tcx> {
    tcx: TyCtxt<'tcx>,
    library: Option<Library>,
}

impl<'tcx> Analyzed<'tcx> {
    pub fn new(tcx: TyCtxt<'tcx>) -> Self {
        Analyzed { tcx, library: None }
    }

    /// The crate reaches into `library`, the package's library a binary links.
    pub fn linking(self, library: Library) -> Self {
        Analyzed {
            library: Some(library),
            ..self
        }
    }

    /// Names every item and finds what each needs that an output language may not express.
    /// Nothing is resolved yet.
    /// What `forced` names is set aside whatever it needs.
    pub fn classify(self, forced: &Forced) -> Classified<'tcx> {
        let (resolver, modules) = declare_crate(self.tcx, self.library);
        let classification = classify(&resolver, &modules, forced);
        Classified {
            resolver,
            modules,
            classification,
        }
    }
}

/// A crate whose items are named and whose needs are known. Only `Analyzed::classify` makes
/// one.
pub struct Classified<'tcx> {
    resolver: Resolver<'tcx>,
    modules: Vec<LocalDefId>,
    classification: Classification,
}

impl<'tcx> Classified<'tcx> {
    /// Decides, against what a back end can do, which items are translated. What the back
    /// end can neither express nor set aside is reported at its span.
    pub fn select(self, capabilities: &Capabilities) -> Selected<'tcx> {
        let selection = select(
            &self.classification,
            capabilities,
            &self.resolver.symbol_table(),
        );
        for rejection in &selection.rejections {
            self.resolver.reject(rejection);
        }
        Selected {
            resolver: self.resolver.setting_aside(
                selection.set_aside,
                selection.islands,
                selection.opaque,
            ),
            modules: self.modules,
            island: selection.build,
        }
    }
}

/// A crate that knows which of its items are translated. Only `Classified::select` makes one.
pub struct Selected<'tcx> {
    resolver: Resolver<'tcx>,
    modules: Vec<LocalDefId>,
    /// How the crate's island is built, when something was set aside for one.
    island: Option<IslandBuild>,
}

impl<'tcx> Selected<'tcx> {
    /// Builds the IR of what is translated. What has no IR form is reported at its span.
    pub fn resolve(self) -> Resolved<'tcx> {
        let tcx = self.resolver.tcx;
        let resolution = resolve_crate(self.resolver, &self.modules);
        Resolved {
            tcx,
            krate: resolution.krate,
            spans: resolution.spans,
            island: self.island,
            failure: resolution.failure,
            module_count: resolution.module_count,
            keys: resolution.keys,
        }
    }
}

/// A crate in the Rydshift IR: every module in it resolved completely. Only
/// `Selected::resolve` makes one.
pub struct Resolved<'tcx> {
    tcx: TyCtxt<'tcx>,
    krate: Crate,
    spans: SpanTable,
    island: Option<IslandBuild>,
    failure: Option<ErrorGuaranteed>,
    module_count: usize,
    keys: Vec<(ItemKey, SymbolId)>,
}

impl Resolved<'_> {
    /// The crate as the binaries of its package link it.
    pub fn library(&self) -> LibraryRef<'_> {
        LibraryRef {
            krate: &self.krate,
            modules: self.module_count,
            spans: self.spans.len(),
            keys: &self.keys,
        }
    }

    /// Runs a back end over the crate.
    pub fn generate(self, backend: &impl Backend) -> Generated {
        let reporter = Reporter {
            resolved: &self,
            failure: Cell::new(None),
        };
        let files = backend.generate_crate(&self.krate, &reporter);
        let failure = self.failure.or(reporter.failure.get());
        let unit = match self.krate.kind {
            CrateKind::Library => Unit::Library,
            CrateKind::Binary { .. } => Unit::Binary,
        };
        let artifact = backend.island_file(&self.krate);
        let output = files.iter().map(|file| file.path.clone()).collect();
        Generated {
            island: self
                .island
                .map(|build| build.manifest(self.krate.name, unit, artifact, output)),
            files,
            failure,
        }
    }
}

/// Reports a back end's errors at the source positions the IR carries.
struct Reporter<'r, 'tcx> {
    resolved: &'r Resolved<'tcx>,
    failure: Cell<Option<ErrorGuaranteed>>,
}

impl Diagnostics for Reporter<'_, '_> {
    fn error(&self, span: SpanId, message: String) {
        let dcx = self.resolved.tcx.dcx();
        let guarantee = match self.resolved.spans.get(span) {
            Some(span) => dcx.span_err(span, message),
            None => dcx.err(message),
        };
        self.failure.set(Some(guarantee));
    }
}

/// The files a back end produced, and whether any stage reported an error. Only
/// `Resolved::generate` makes one.
pub struct Generated {
    pub files: Vec<OutputFile>,
    /// The build of the crate's island, when the crate has one.
    pub island: Option<Manifest>,
    pub failure: Option<ErrorGuaranteed>,
}
