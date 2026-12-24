//! What rydshift does inside a rustc session, once rustc has analysed the crate.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;

use rustc_driver::Compilation;
use rustc_hir::def_id::LOCAL_CRATE;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_session::config::NextSolverConfig;
use rydshift_ir::capacity::StringCapacity;
use rydshift_ir::island::manifest::{Manifest, Unit};
use rydshift_ir::island::path::Forced;
use rydshift_ir::island::shim::rooted::standard_names;
use rydshift_ir::island::shim::values::{Families, INTERNAL_FEATURES, program_module};
use rydshift_ir::link::{BodyWriter, ItemPath, write_library};
use rydshift_ir::places::PublishedAddressed;
use rydshift_ir::symbol::CrateKey;
use rydshift_ir::translation::Translation;
use rydshift_ir::{Origin, Release};

use super::back_end::Plugin;
use super::injected::Appending;
use super::island::write_manifest;
use super::link::{Reach, linked_crates, write_reach};
use super::packaging::Kept;
use super::published_addresses::{keep_imported, published_of};
use super::unnamed::{self, Unnamed};
use crate::pipeline::{Analyzed, Resolved};
use crate::resolve::local_crate_key;

/// What the crate a session analyses is to the build.
pub(super) enum Role {
    /// A crate of the package being built, translated whole and written to `out`.
    Package {
        out: PathBuf,
        /// What `[island]` sets aside of the crate.
        forced: Forced,
        /// Where the manifest of a crate with an island is kept for the build that follows,
        /// when one follows.
        manifests: Option<PathBuf>,
        /// Where the crate says which items of its dependencies it reaches, when it has
        /// dependencies that are generated after it.
        reach: Option<PathBuf>,
        /// What the build is told of the crate when it packages it to publish.
        packaging: Option<Packaging>,
        /// What the build decided of strings' capacity for the whole program, where it analyses
        /// the package again because one crate of it reads one that another could not see.
        string_capacity: Option<StringCapacity>,
    },
    /// A crate the package depends on. Its IR is kept for the crates that link it, and what
    /// they reach of it is generated once the build has analysed them, at `origin`.
    Dependency {
        origin: Origin,
        /// The items a published translation of it does not have.
        absent: BTreeSet<ItemPath>,
        /// What a published translation of it keeps of shared references, which the crates that
        /// link it hand its functions as it keeps them.
        addressed: PublishedAddressed,
    },
}

/// A library packaged to publish: every item of it that can be translated is generated, and
/// what cannot be is left out of the package rather than failing the build.
pub(super) struct Packaging {
    /// Where the session keeps what it says of the package.
    pub(super) kept: PathBuf,
    /// The features the library is built with.
    pub(super) features: Vec<String>,
    /// What it is published as.
    pub(super) published: Release,
}

pub(super) struct Callbacks {
    pub(super) role: Role,
    /// The back end the crate is generated with.
    pub(super) back_end: Plugin,
    /// What `[translation]` decides of the crate.
    pub(super) translation: Translation,
    /// What is done with a path of the settings that names nothing in the crate.
    pub(super) unnamed: Unnamed,
    /// Where each crate leaves its IR for the crates that link it, when it is built with them.
    pub(super) links: Option<PathBuf>,
    pub(super) after: Compilation,
    pub(super) failed: bool,
    /// The program's code of each family of island values found so far, by its name, which the
    /// crate is analysed with.
    pub(super) island_values: Families,
    /// Whether the classification found island values the crate was not analysed with, which
    /// it is analysed again with.
    pub(super) rerun: bool,
}

/// Runs rustc with `callbacks`, which are told what it analyses.
pub(super) fn run_rustc(mut args: Vec<String>, mut callbacks: Callbacks) -> ExitCode {
    args.push("-Zno-steal-thir".to_string());
    // The identities of composed types are tabulated from rustc's monomorphization
    // (`resolve/layouts/identities.rs`), which a session that only checks gives no roots of a
    // library and no bodies of the crates it links: every function is a root, and every crate
    // keeps every body.
    args.push("-Clink-dead-code".to_string());
    if callbacks.links.is_some() && !is_binary_crate_args(&args) {
        args.push("-Zalways-encode-mir".to_string());
    }
    // The instances of a generic function are read from that monomorphization too, which lists
    // what each body names only where no optimization folded a call away: inlining, or a pass
    // that prunes what the platform's uninhabited bindings make unreachable.
    args.push("-Zmir-opt-level=0".to_string());
    let platforms = match callbacks.back_end.validated_capabilities() {
        Ok(capabilities) => capabilities.hosts,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    super::tool::declare_tool(&mut args, &platforms);
    let code = loop {
        let code = rustc_driver::catch_with_exit_code(|| {
            rustc_driver::compiler_entrypoint(&args, &mut callbacks)
        });
        if !std::mem::take(&mut callbacks.rerun) {
            break code;
        }
    };
    if callbacks.failed {
        return ExitCode::FAILURE;
    }
    code
}

/// The flag that has rustc prove traits as `stable_solver` has a session prove them, last
/// among its arguments so that it is the one that holds.
pub(super) const STABLE_SOLVER: &str = "-Znext-solver=coherence";

/// Has `config` prove traits as stable Rust does, with the next solver for coherence alone: a
/// nightly's default proves with it everywhere, which infers otherwise than the compiler a
/// crate is built with, and rejects crates that compiler accepts.
pub(super) fn stable_solver(config: &mut Config) {
    config.opts.unstable_opts.next_solver = NextSolverConfig::Coherence;
}

impl rustc_driver::Callbacks for Callbacks {
    fn config(&mut self, config: &mut Config) {
        stable_solver(config);
        if self.island_values.is_empty() {
            return;
        }
        // The island values implement the unstable methods of the traits they implement.
        config.opts.unstable_opts.crate_attr.extend(
            self.island_values
                .features
                .iter()
                .map(|feature| format!("feature({feature})")),
        );
        // What a `const fn` that crosses by an adapter selects with is the compiler's own.
        if self
            .island_values
            .features
            .iter()
            .any(|feature| INTERNAL_FEATURES.contains(&feature.as_str()))
        {
            config
                .opts
                .unstable_opts
                .crate_attr
                .push("allow(internal_features)".to_owned());
        }
        let values = program_module(&self.island_values);
        let written = std::iter::once(values.as_str()).chain(self.island_values.adapters.texts());
        let module = format!("\n{}{values}", standard_names(written));
        let adapters = self.island_values.adapters.clone();
        if let Some(loader) = Appending::new(&config.input, module, adapters) {
            config.file_loader = Some(Box::new(loader));
        }
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        if tcx.dcx().has_errors().is_some() {
            return Compilation::Stop;
        }
        match self.analyse(tcx) {
            Ok(()) if self.rerun => Compilation::Stop,
            Ok(()) if !self.failed => self.after,
            Ok(()) => Compilation::Stop,
            Err(message) => {
                tcx.dcx().err(message);
                self.failed = true;
                Compilation::Stop
            }
        }
    }
}

impl Callbacks {
    fn analyse(&mut self, tcx: TyCtxt<'_>) -> Result<(), String> {
        let mut analyzed = match &self.role {
            Role::Package {
                packaging: None, ..
            } => Analyzed::new(tcx),
            Role::Package {
                packaging: Some(packaging),
                ..
            } => Analyzed::packaged(tcx, packaging.published.clone()),
            Role::Dependency { origin, absent, .. } => Analyzed::dependency(
                tcx,
                identified_dependency(origin, local_crate_key(tcx)),
                absent.clone(),
            ),
        };
        if let Some(links) = &self.links {
            let linked =
                linked_crates(links, tcx).map_err(|message| format!("rydshift: {message}"))?;
            analyzed = analyzed.linking(linked);
            // Binaries never write a link library, so keep their bodies in memory instead of
            // round-tripping them through `bodies.json`.
            if tcx.entry_fn(()).is_none() {
                let bodies = BodyWriter::create(links, local_crate_key(tcx))
                    .map_err(|message| format!("rydshift: {message}"))?;
                analyzed = analyzed.holding(bodies);
            }
        }
        analyzed = analyzed
            .translating(self.translation.clone())
            .injecting(self.island_values.clone());
        let unnamed = Rc::default();
        if !matches!(self.unnamed, Unnamed::Refused) {
            analyzed = analyzed.sharing_its_name(Rc::clone(&unnamed));
        }
        let no_islands = Forced::default();
        let forced = match &self.role {
            Role::Package { forced, .. } => forced,
            Role::Dependency { .. } => &no_islands,
        };
        let capabilities = self.back_end.validated_capabilities()?;
        let selected = match analyzed
            .classify(forced, &capabilities)
            .select(&capabilities)
        {
            Ok(selected) => selected,
            // A crate that has errors already is not analysed again for the island values.
            Err(written) if tcx.dcx().has_errors().is_none() => {
                self.island_values = written;
                self.rerun = true;
                return Ok(());
            }
            Err(_) => {
                self.failed = true;
                return Ok(());
            }
        };
        let mut resolved = selected.resolve();
        match &self.unnamed {
            Unnamed::Refused => {}
            Unnamed::Kept(path) => {
                unnamed::keep(path, &unnamed.borrow())
                    .map_err(|message| format!("rydshift: {message}"))?;
            }
            Unnamed::Noted => {
                for message in unnamed.borrow().iter() {
                    tcx.dcx().note(unnamed::noted(message));
                }
            }
        }
        // A library is handed on to the crates that link it, which are analysed after it.
        if let Some(links) = &self.links
            && tcx.entry_fn(()).is_none()
        {
            let bodies = resolved.take_bodies();
            let locations = resolved.locations();
            let library = resolved.library(&locations);
            write_library(links, local_crate_key(tcx), &library, bodies)
                .map_err(|message| format!("rydshift: {message}"))?;
            // A published translation's functions keep what its entry says, which the crates that
            // link it read as this build numbers its items.
            if let Role::Dependency { addressed, .. } = &self.role
                && !addressed.is_empty()
            {
                let back_end = self.back_end.validated_capabilities()?.name;
                keep_imported(tcx, links, &library, &back_end, addressed)?;
            }
        }
        match &self.role {
            // What it wrote out of a crate no other links is never read again.
            Role::Dependency { .. } => resolved
                .take_bodies()
                .map_or(Ok(()), BodyWriter::finish)
                .map_err(|message| format!("rydshift: {message}")),
            Role::Package {
                out,
                manifests,
                reach,
                packaging,
                string_capacity,
                ..
            } => {
                // Bodies written out by `write_library` stay on disk and are restored directly
                // inside the plugin process (`Generate::restore_bodies`), avoiding a driver-side
                // read and full-body pipe round-trip.
                if let Some(bodies) = resolved.take_bodies() {
                    bodies
                        .finish()
                        .map_err(|message| format!("rydshift: {message}"))?;
                }
                let reached = resolved.reached_dependencies();
                let published_islands = resolved.published_islands();
                let has_island = resolved.has_island();
                let kept = packaging.as_ref().map(|packaging| {
                    (
                        &packaging.kept,
                        Kept {
                            addressed: PublishedAddressed::default(),
                            absent: resolved.absent_paths().to_vec(),
                            features: packaging.features.clone(),
                            failures: resolved.failures().to_vec(),
                            files: Vec::new(),
                        },
                    )
                });
                let generation = generate(
                    tcx,
                    resolved,
                    &self.back_end,
                    out,
                    manifests.as_deref(),
                    *string_capacity,
                );
                self.failed |= generation.failed;
                if let Some(reach) = reach {
                    let unit = match tcx.entry_fn(()) {
                        Some(_) => Unit::Binary,
                        None => Unit::Library,
                    };
                    let crate_reach = Reach {
                        crate_name: tcx.crate_name(LOCAL_CRATE).to_string(),
                        unit,
                        symbols: reached,
                        published_islands,
                        island_file: generation.island_file.clone(),
                        string_capacity: generation.string_capacity,
                        read_capacity: generation.read_capacity,
                    };
                    write_reach(reach, &crate_reach)
                        .map_err(|message| format!("rydshift: {message}"))?;
                }
                if let Some((path, mut kept)) = kept {
                    // The back end kept what the library's functions keep of references as it
                    // generated them, which its registry entry names by item paths.
                    if let Some(links) = &self.links {
                        let back_end = self.back_end.validated_capabilities()?.name;
                        kept.addressed = published_of(tcx, links, local_crate_key(tcx), &back_end)?;
                    }
                    kept.files = generation.files;
                    kept.files
                        .extend(generation.island_file.filter(|_| has_island));
                    let text = serde_json::to_string(&kept).map_err(|error| {
                        format!("rydshift: cannot keep what was packaged: {error}")
                    })?;
                    std::fs::write(path, text).map_err(|error| {
                        format!("rydshift: cannot write {}: {error}", path.display())
                    })?;
                }
                Ok(())
            }
        }
    }
}

/// The origin of a dependency once rustc has exposed its stable crate key. Cargo may compile two
/// crates of one name and version from different sources or with distinct identities.
fn identified_dependency(origin: &Origin, key: CrateKey) -> Origin {
    match origin {
        Origin::Dependency { directory } => Origin::Dependency {
            directory: format!("{directory}-{:016x}", key.0),
        },
        Origin::Package { published } => Origin::Package {
            published: published.clone(),
        },
        Origin::Published(release) => Origin::Published(release.clone()),
    }
}

/// What generating a crate of the package did: the files it wrote, where the back end puts its
/// island, and whether anything failed, which was reported.
struct Generation {
    files: Vec<PathBuf>,
    island_file: Option<PathBuf>,
    failed: bool,
    string_capacity: StringCapacity,
    read_capacity: StringCapacity,
}

/// Generates a crate of the package into `out`, and keeps how its island is built.
fn generate(
    tcx: TyCtxt<'_>,
    resolved: Resolved<'_>,
    backend: &Plugin,
    out: &Path,
    manifests: Option<&Path>,
    program: Option<StringCapacity>,
) -> Generation {
    let generated = resolved.generate(backend, program);
    let island_file = generated.island_file.clone();
    let (string_capacity, read_capacity) = (generated.string_capacity, generated.read_capacity);
    // A crate that could not be generated is not written: what was would be part of a program.
    if generated.failure.is_some() {
        return Generation {
            files: Vec::new(),
            island_file,
            failed: true,
            string_capacity,
            read_capacity,
        };
    }
    let mut failed = false;
    // A crate whose island cannot be built is not written: its code would load nothing.
    if let Some(manifest) = &generated.island
        && let Err(message) = keep(manifests, manifest)
    {
        tcx.dcx().err(message);
        return Generation {
            files: Vec::new(),
            island_file,
            failed: true,
            string_capacity,
            read_capacity,
        };
    }
    let mut files = Vec::with_capacity(generated.files.len());
    for file in generated.files {
        let path = out.join(&file.path);
        files.push(file.path.clone());
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, file.code));
        if let Err(error) = written {
            tcx.dcx().err(format!(
                "rydshift: cannot write {}: {error}",
                path.display()
            ));
            failed = true;
        }
    }
    if let Some(manifest) = &generated.island {
        files.push(manifest.artifact.clone());
    }
    Generation {
        files,
        island_file,
        failed,
        string_capacity,
        read_capacity,
    }
}

/// Whether `args` compiles a binary crate alone (no library crate type that other crates link).
pub(super) fn is_binary_crate_args(args: &[String]) -> bool {
    let mut saw_bin = false;
    let mut saw_lib = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let value = if arg == "--crate-type" {
            iter.next().map(String::as_str)
        } else {
            arg.strip_prefix("--crate-type=")
        };
        if let Some(types) = value {
            for kind in types.split(',') {
                if kind == "bin" {
                    saw_bin = true;
                } else {
                    saw_lib = true;
                }
            }
        }
    }
    saw_bin && !saw_lib
}

/// Hands the crate's island on to the build that compiles it.
fn keep(manifests: Option<&Path>, manifest: &Manifest) -> Result<(), String> {
    match manifests {
        Some(directory) => {
            write_manifest(directory, manifest).map_err(|message| format!("rydshift: {message}"))
        }
        None => Err(format!(
            "rydshift: `{}` has functions that need an island, and this build has nowhere to keep how to build it",
            manifest.crate_name
        )),
    }
}
