//! The rustc session that compiles an island: the crate as it is, with an export for each
//! island function and what the exports stand on written into the source as it is read.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use rustc_driver::Compilation;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_span::source_map::{FileLoader, RealFileLoader};
use rydshift_ir::host::HostPlatform;
use rydshift_ir::island::manifest::{Injection, Manifest, SourceFile, Unit, inject, unit_name};
use rydshift_ir::island::shim::{ISLAND_FEATURES, PROXY_FEATURES, WIDE_ATOMICS_FEATURE};

use super::super::BINARY_ENV;
use super::super::callbacks::STABLE_SOLVER;
use super::super::messages::resolved;
use super::super::roles::{is_package, mark};
use super::super::tool::{PLATFORMS_ENV, declare_tool, for_target, platforms_of};
use super::super::wrapper::compiled_unchanged;
use super::binary::BinaryArtifact;
use super::dep_info::forget_served;
use super::exports::{provide, read_held};
use super::externs;
use super::patched::{self, Numbered, Patched};
use super::toolchain::libc_constants;
use super::random;
use super::system::AnalysedSystem;
use super::toolchain::TABLES;
use super::units::record;
use super::written::{
    Role, Written, find_written, given_root, reached, sessions, source_files, written_hash,
};
use crate::resolve::classify::layout::layout_facts;

/// Reads source files from disk, writes into the ones the manifest names, and serves the
/// files it lists that are not on disk.
struct Loader {
    /// What is written into each file, by the file as it is found on disk.
    injections: BTreeMap<PathBuf, Vec<Injection>>,
    /// The source of each file that is not on disk, by where it would be.
    files: BTreeMap<PathBuf, String>,
    /// What is replaced in each file of a crate whose WASI code the island patches.
    replaced: BTreeMap<PathBuf, Vec<(&'static str, &'static str, usize)>>,
    /// The files of the `libc` crate that take the island's numbering, where the crate is it.
    numbered: Option<Numbered>,
    /// The system a crate of the program's own was analysed for, which its source reads.
    system: Option<AnalysedSystem>,
}

impl Loader {
    /// The loader of a crate whose root module is the file `root`, with `injections` written
    /// into it and `files` served, whose root rustc is given as `given`. The analysis knows the
    /// root by its resolved path, and rustc looks for the modules a root declares beside the
    /// path it is given, which is another where the root is a symbolic link.
    fn new(
        root: &Path,
        written: Vec<Injection>,
        served: &[SourceFile],
        given: Option<&Path>,
    ) -> Self {
        let mut injections: BTreeMap<PathBuf, Vec<Injection>> = BTreeMap::new();
        for injection in written {
            injections
                .entry(injection.file.clone())
                .or_default()
                .push(injection);
        }
        let beside = given
            .and_then(Path::parent)
            .and_then(|directory| std::fs::canonicalize(directory).ok());
        let files = served
            .iter()
            .map(|file| {
                let path = match (
                    &beside,
                    root.parent()
                        .and_then(|directory| file.path.strip_prefix(directory).ok()),
                ) {
                    (Some(beside), Some(relative)) => beside.join(relative),
                    (None, _) | (_, None) => file.path.clone(),
                };
                (path, file.source.clone())
            })
            .collect();
        Loader {
            injections,
            files,
            replaced: BTreeMap::new(),
            numbered: None,
            system: None,
        }
    }

    /// The source of the file at `path` when it is one of those that are not on disk. Such
    /// a file is found by the directory that is: rustc names it by the path it was given the
    /// crate's root by, which need not be the one the manifest has.
    fn served(&self, path: &Path) -> Option<&String> {
        let absolute = RealFileLoader.current_directory().ok()?.join(path);
        let mut missing = Vec::new();
        let mut existing = absolute.as_path();
        let found = loop {
            match std::fs::canonicalize(existing) {
                Ok(found) => break found,
                Err(_) => {
                    missing.push(existing.file_name()?);
                    existing = existing.parent()?;
                }
            }
        };
        self.files.get(
            &missing
                .iter()
                .rev()
                .fold(found, |path, part| path.join(part)),
        )
    }
}

impl FileLoader for Loader {
    fn file_exists(&self, path: &Path) -> bool {
        self.served(path).is_some() || RealFileLoader.file_exists(path)
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        if let Some(source) = self.served(path) {
            return Ok(source.clone());
        }
        let text = RealFileLoader.read_file(path)?;
        let file = std::fs::canonicalize(path)?;
        let text = match &self.system {
            Some(system) => system.reading(text),
            None => text,
        };
        let text = match self.injections.get(&file) {
            Some(injections) => inject(text, injections)
                .map_err(|misplaced| io::Error::other(format!("rydshift: {misplaced}")))?,
            None => text,
        };
        let text = match &self.numbered {
            Some(numbered) if numbered.files.contains(&file) => {
                libc_constants(&text, &numbered.values)
            }
            Some(_) | None => text,
        };
        match self.replaced.get(&file) {
            Some(edits) => {
                let package = format!(
                    "{} {}",
                    std::env::var("CARGO_PKG_NAME").unwrap_or_default(),
                    std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
                );
                patched::replaced(text, &package, &file, edits).map_err(io::Error::other)
            }
            None => Ok(text),
        }
    }

    fn read_binary_file(&self, path: &Path) -> io::Result<Arc<[u8]>> {
        RealFileLoader.read_binary_file(path)
    }

    fn current_directory(&self) -> io::Result<PathBuf> {
        RealFileLoader.current_directory()
    }
}

struct Callbacks {
    /// What the crate's island functions were analysed with, which the island is held to. A
    /// crate with no island of its own, which only has codecs written into it, runs nothing the
    /// analysis decided and is held to nothing.
    manifest: Option<Manifest>,
    /// The loader, until the session takes it.
    loader: Option<Loader>,
    failed: bool,
}

impl rustc_driver::Callbacks for Callbacks {
    fn config(&mut self, config: &mut Config) {
        super::super::callbacks::stable_solver(config);
        provide(config);
        if let Some(loader) = self.loader.take() {
            config.file_loader = Some(Box::new(loader));
        }
    }

    fn after_crate_root_parsing(
        &mut self,
        compiler: &Compiler,
        _krate: &mut rustc_ast::Crate,
    ) -> Compilation {
        let Some(manifest) = &self.manifest else {
            return Compilation::Continue;
        };
        let session = &compiler.sess;
        let same = session.overflow_checks() == manifest.overflow_checks
            && session.opts.debug_assertions == manifest.debug_assertions;
        if same {
            return Compilation::Continue;
        }
        session.dcx().err(
            "rydshift: the island is not compiled with the overflow checks and debug assertions the crate was analysed with",
        );
        self.failed = true;
        Compilation::Stop
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        if tcx.dcx().has_errors().is_some() {
            return Compilation::Stop;
        }
        // A type is laid out for the island's target here, and was laid out for another when
        // the crate was analysed.
        let analysed = self
            .manifest
            .as_ref()
            .map_or(&[][..], |manifest| &manifest.layouts[..]);
        for (fact, span) in layout_facts(tcx) {
            let disagreement = analysed
                .iter()
                .filter(|analysed| fact.is_asked_where(analysed))
                .find_map(|analysed| fact.disagreement(analysed));
            if let Some(message) = disagreement {
                tcx.dcx().span_err(span, message);
                self.failed = true;
            }
        }
        if self.failed {
            Compilation::Stop
        } else {
            Compilation::Continue
        }
    }
}

/// The value rustc is given for `flag`.
pub(super) fn value_of<'args>(args: &'args [String], flag: &str) -> Option<&'args str> {
    args.iter()
        .skip_while(|argument| *argument != flag)
        .nth(1)
        .map(String::as_str)
}

/// Compiles the crate these rustc arguments name for an island, with what its manifest in
/// `manifests` says is written into it. A crate of the package with no manifest has nothing
/// set aside, and is compiled as it is: a binary's island holds its library whether or not
/// the library has island functions of its own.
pub(in crate::driver) fn run(mut args: Vec<String>, manifests: &Path) -> ExitCode {
    if let Err(message) = read_held() {
        eprintln!("error: {message}");
        return ExitCode::FAILURE;
    }
    let rustc_args = args.get(1..).unwrap_or_default();
    let unit = match value_of(rustc_args, "--crate-type") {
        Some("bin") => Unit::Binary,
        _ => Unit::Library,
    };
    let crate_name = value_of(rustc_args, "--crate-name")
        .unwrap_or_default()
        .to_owned();
    let name = unit_name(unit, &crate_name);
    let found = role_of(rustc_args).and_then(|role| {
        externs::record(rustc_args)?;
        let written = find_written(manifests, role, &name, rustc_args)?;
        record_written(manifests, role, &name, rustc_args)?;
        Ok(written)
    });
    let found = match found {
        Ok(found) => found,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(message) = rewrite_binary(&mut args, unit, &crate_name) {
        eprintln!("error: {message}");
        return ExitCode::FAILURE;
    }
    // getrandom has no backend for the island's target unless one is written into it.
    let backend = match random::backend(&args) {
        Ok(backend) => backend,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    // A crate whose WASI code assumes less than the island's host gives is compiled as unix's.
    let patched = match patched::patched(&args) {
        Ok(patched) => patched,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    let system = match AnalysedSystem::of(&args) {
        Ok(system) => system,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    // A crate of the package's manifest, or else a dependency's, or else one that has only
    // codecs written into it, or only a backend, or only patches, or only its own system.
    let written = |root: PathBuf| Written {
        manifest: None,
        root,
        injections: Vec::new(),
        files: Vec::new(),
    };
    let Written {
        manifest,
        root,
        mut injections,
        files,
    } = match (found, &backend, &patched) {
        (Some(found), _, _) => found,
        (None, None, None) if system.is_some() => {
            let root = source_files(&args).next().map(PathBuf::from);
            written(root.unwrap_or_default())
        }
        (None, Some(backend), _) => written(backend.injection.file.clone()),
        (None, None, Some(patched)) => written(patched.root.clone()),
        (None, None, None) => return compiled_as_it_is(args),
    };
    if let Some(backend) = backend {
        args.extend(backend.flags);
        injections.push(backend.injection);
    }
    let (replaced, numbered) = match patched {
        Some(Patched {
            files,
            flags,
            injections: written,
            numbered,
            ..
        }) => {
            args.extend(flags);
            injections.extend(written);
            (files, numbered)
        }
        None => (Vec::new(), None),
    };
    if let Some(system) = &system {
        args.extend(system.arguments());
    }
    // The crate's lints ran when it was analysed, and what is written into it is not the
    // crate's to answer for.
    if !args.iter().any(|argument| argument == "--cap-lints") {
        args.extend(["--cap-lints".to_string(), "allow".to_string()]);
    }
    // The bodies are read again after analysis, for what they ask of layouts.
    args.push("-Zno-steal-thir".to_string());
    // A formatter lent to the island is made from the options the host hands over, an
    // `io::Error` made as the library makes one, and every kind of one is named.
    args.extend(
        ISLAND_FEATURES
            .iter()
            .chain(&PROXY_FEATURES)
            .map(|feature| format!("-Zcrate-attr=feature({feature})")),
    );
    args.push(format!("-Zcrate-attr={WIDE_ATOMICS_FEATURE}"));
    // What is written into the crate calls the methods of the standard library it implements.
    args.extend(
        manifest
            .iter()
            .flat_map(|manifest| manifest.features.iter())
            .map(|feature| format!("-Zcrate-attr=feature({feature})")),
    );
    // The codec of a map of `RandomState` reads its hasher's keys, which the island toolchain's
    // standard library hands over.
    args.extend([
        "--cfg".to_owned(),
        TABLES.to_owned(),
        format!("-Zcrate-attr=feature({TABLES})"),
    ]);
    // The support's atomics of 128 bits are written by every crate of the island, weakly.
    args.push("-Zcrate-attr=feature(linkage)".to_string());
    // What is written into the crate names the standard library, which a crate without it does
    // not declare.
    args.extend(["--extern".to_string(), "std".to_string()]);
    match reached(&args, &injections) {
        Ok(reached) => args.extend(reached),
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    }
    // The island compiles the code the analysis read.
    let platforms = match island_platforms() {
        Ok(platforms) => platforms,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    declare_tool(&mut args, &platforms);
    let mut loader = Loader::new(&root, injections, &files, given_root(&args, &root));
    loader.replaced.extend(replaced);
    loader.numbered = numbered;
    loader.system = system;
    let mut callbacks = Callbacks {
        loader: Some(loader),
        manifest,
        failed: false,
    };
    let code = rustc_driver::catch_with_exit_code(|| {
        rustc_driver::compiler_entrypoint(&args, &mut callbacks)
    });
    if callbacks.failed {
        return ExitCode::FAILURE;
    }
    if let Err(message) = forget_served(&args) {
        eprintln!("error: {message}");
        return ExitCode::FAILURE;
    }
    code
}

/// What the crate of these rustc arguments is to the island: the unit of a package's own is marked
/// as one.
fn role_of(rustc_args: &[String]) -> Result<Role, String> {
    if !is_package() || !for_target(rustc_args) {
        return Ok(Role::Dependency);
    }
    if let Some(out_dir) = value_of(rustc_args, "--out-dir") {
        mark(Path::new(out_dir))?;
    }
    Ok(Role::Package)
}

/// Says beside the unit of these rustc arguments what `manifests` has written into its crate, kept
/// as `name`, where it is compiled for the target.
fn record_written(
    manifests: &Path,
    role: Role,
    name: &str,
    rustc_args: &[String],
) -> Result<(), String> {
    let (true, Some(given)) = (for_target(rustc_args), source_files(rustc_args).next()) else {
        return Ok(());
    };
    let platforms = std::env::var(PLATFORMS_ENV).map_err(untold)?;
    let written = written_hash(
        manifests,
        role,
        name,
        &resolved(given)?,
        &sessions(&platforms),
    )?;
    record(rustc_args, written)
}

/// The files of Rust source among `args`.
pub(super) fn source_files(args: &[String]) -> impl Iterator<Item = &Path> {
    args.iter()
        .map(Path::new)
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
}

/// The crate's root as rustc is given it among `args`: the file that resolves to `root`.
pub(super) fn given_root<'args>(args: &'args [String], root: &Path) -> Option<&'args Path> {
    source_files(args)
        .find(|path| std::fs::canonicalize(path).is_ok_and(|resolved| resolved == root))
}

/// Compiles the binary the build asks of as the crate type of its island, into the file the
/// build reads: `args` are the rustc arguments of the crate `crate_name`, of `unit`.
fn rewrite_binary(args: &mut Vec<String>, unit: Unit, crate_name: &str) -> Result<(), String> {
    let Some(written) = std::env::var_os(BINARY_ENV) else {
        return Ok(());
    };
    let binary: BinaryArtifact = serde_json::from_str(&written.to_string_lossy())
        .map_err(|error| format!("cannot read the island of a binary: {error}"))?;
    match unit {
        Unit::Binary if binary.crate_name == crate_name => binary.rewrite(args),
        Unit::Binary | Unit::Library => Ok(()),
    }
}

/// Runs rustc on `args` as cargo asked, with nothing written into the crate: the code the
/// analysis read, so a crate for the target is told of the tool as the analysis told it, and
/// its traits are proved as the analysis proved them. Its lints ran when it was analysed, and a
/// package the island compiles from a copy is a path dependency, whose lints cargo leaves on.
fn compiled_as_it_is(mut args: Vec<String>) -> ExitCode {
    if !args.iter().any(|argument| argument == "--cap-lints") {
        args.extend(["--cap-lints".to_owned(), "allow".to_owned()]);
    }
    if for_target(&args) {
        let platforms = match island_platforms() {
            Ok(platforms) => platforms,
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::FAILURE;
            }
        };
        declare_tool(&mut args, &platforms);
    }
    args.push(STABLE_SOLVER.to_owned());
    let Some((rustc, rustc_args)) = args.split_first() else {
        eprintln!("error: the rustc wrapper was run without a compiler");
        return ExitCode::FAILURE;
    };
    compiled_unchanged(rustc, rustc_args)
}

/// The platforms the back end reaches, which the build that runs the island's cargo tells it of,
/// so the island compiles the code the analysis read.
fn island_platforms() -> Result<BTreeSet<HostPlatform>, String> {
    platforms_of(&std::env::var(PLATFORMS_ENV).map_err(untold)?)
}

fn untold(error: std::env::VarError) -> String {
    format!("rydshift: an island's session is not told the platforms its back end reaches: {error}")
}
