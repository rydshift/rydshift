//! The cargo rustc wrapper and the callbacks that emit TypeScript.

use std::path::{Path, PathBuf};
use std::process::{Command as Process, ExitCode};

use rustc_driver::Compilation;
use rustc_hir::def_id::LOCAL_CRATE;
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;

use super::island::file::FileCrate;
use super::island::{session, write_manifest};
use super::link::{linked_library, write_library};
use super::toolchain::Toolchain;
use super::{
    CrateKind, ISLAND_ENV, ISLANDS_ENV, LINKS_ENV, MANIFESTS_ENV, OUT_ENV, PACKAGE_ENV, WASM_ENV,
};
use crate::codegen::traits::Backend;
use crate::codegen::typescript::{TypeScript, Wasm};
use crate::island::manifest::Manifest;
use crate::island::path::Forced;
use crate::pipeline::Analyzed;

/// Invoked by cargo in place of rustc, as `<wrapper> <rustc> <rustc args...>`.
pub fn run_as_wrapper(args: &[String]) -> ExitCode {
    let [_, rustc_and_args @ ..] = args else {
        eprintln!("error: the rustc wrapper was run without a compiler");
        return ExitCode::FAILURE;
    };
    let Some((rustc, rustc_args)) = rustc_and_args.split_first() else {
        eprintln!("error: the rustc wrapper was run without a compiler");
        return ExitCode::FAILURE;
    };
    let out = std::env::var_os(OUT_ENV).map(PathBuf::from);
    let wasm = if std::env::var_os(WASM_ENV).is_some() {
        Wasm::Enabled
    } else {
        Wasm::Disabled
    };
    let translated = translates(rustc_args);
    if let (true, Some(manifests)) = (translated, std::env::var_os(ISLAND_ENV)) {
        return session::run(rustc_and_args.to_vec(), Path::new(&manifests));
    }
    match (translated, out) {
        (true, Some(out)) => {
            let forced = match forced_for(rustc_args) {
                Ok(forced) => forced,
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::FAILURE;
                }
            };
            let callbacks = Callbacks {
                out,
                wasm,
                manifests: std::env::var_os(MANIFESTS_ENV).map(PathBuf::from),
                links: std::env::var_os(LINKS_ENV).map(PathBuf::from),
                forced,
                after: Compilation::Continue,
                failed: false,
            };
            run_rustc(rustc_and_args.to_vec(), callbacks)
        }
        _ => match Process::new(rustc).args(rustc_args).status() {
            Ok(status) if status.success() => ExitCode::SUCCESS,
            Ok(status) => ExitCode::from(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1)),
            Err(error) => {
                eprintln!("error: cannot run rustc: {error}");
                ExitCode::FAILURE
            }
        },
    }
}

/// What `[island]` sets aside of the crate these rustc arguments compile.
fn forced_for(rustc_args: &[String]) -> Result<Forced, String> {
    let Some(written) = std::env::var_os(ISLANDS_ENV) else {
        return Ok(Forced::default());
    };
    let forced: Forced = serde_json::from_str(&written.to_string_lossy())
        .map_err(|error| format!("cannot read what `[island]` sets aside: {error}"))?;
    let crate_name = rustc_args
        .iter()
        .position(|argument| argument == "--crate-name")
        .and_then(|index| rustc_args.get(index + 1))
        .map_or("", String::as_str);
    Ok(forced.of_crate(crate_name))
}

/// Whether this rustc invocation compiles a library or binary of the package being translated.
/// Its build script and proc macros run at build time and are compiled normally.
fn translates(rustc_args: &[String]) -> bool {
    let value_of = |flag: &str| {
        rustc_args
            .iter()
            .position(|argument| argument == flag)
            .and_then(|index| rustc_args.get(index + 1))
    };
    let Some(crate_name) = value_of("--crate-name") else {
        return false;
    };
    let is_package = std::env::var("CARGO_PRIMARY_PACKAGE").is_ok()
        && std::env::var(PACKAGE_ENV)
            .is_ok_and(|package| std::env::var("CARGO_PKG_NAME").is_ok_and(|name| name == package));
    is_package
        && !crate_name.starts_with("build_script_")
        && value_of("--crate-type").is_none_or(|crate_type| crate_type != "proc-macro")
}

/// `rydshift compile`: the file is analysed here, as a crate of its own. When something in
/// it needs an island, the island is built from a package written around the file.
pub(super) fn compile_file(file: &Path, kind: CrateKind, wasm: Wasm, out: &Path) -> ExitCode {
    let crate_type = match kind {
        CrateKind::Library => "lib",
        CrateKind::Binary => "bin",
    };
    let alone = match FileCrate::of(file, kind) {
        Ok(alone) => alone,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(message) = alone.clear_manifests() {
        eprintln!("error: {message}");
        return ExitCode::FAILURE;
    }
    let args = vec![
        "rustc".to_string(),
        alone.file.display().to_string(),
        "--crate-name".to_string(),
        alone.crate_name.clone(),
        "--crate-type".to_string(),
        crate_type.to_string(),
        "--edition".to_string(),
        "2024".to_string(),
    ];
    let callbacks = Callbacks {
        out: out.to_path_buf(),
        wasm,
        manifests: Some(alone.manifests()),
        links: None,
        forced: Forced::default(),
        after: Compilation::Stop,
        failed: false,
    };
    let analysed = run_rustc(args, callbacks);
    if analysed != ExitCode::SUCCESS {
        return analysed;
    }
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            eprintln!("error: cannot locate the rydshift executable: {error}");
            return ExitCode::FAILURE;
        }
    };
    let built =
        Toolchain::linked().and_then(|toolchain| alone.build_islands(&toolchain, &exe, out));
    match built {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run_rustc(mut args: Vec<String>, mut callbacks: Callbacks) -> ExitCode {
    args.push("-Zno-steal-thir".to_string());
    let code =
        rustc_driver::catch_with_exit_code(|| rustc_driver::run_compiler(&args, &mut callbacks));
    if callbacks.failed {
        return ExitCode::FAILURE;
    }
    code
}

struct Callbacks {
    out: PathBuf,
    wasm: Wasm,
    /// Where the manifest of a crate with an island is kept for the build that follows, when
    /// one follows.
    manifests: Option<PathBuf>,
    /// Where the package's library leaves its IR for the binaries, when they are built after it.
    links: Option<PathBuf>,
    /// What `[island]` sets aside of the crate.
    forced: Forced,
    after: Compilation,
    failed: bool,
}

impl Callbacks {
    /// Hands the crate's island on to the build that compiles it.
    fn keep(&self, manifest: &Manifest) -> Result<(), String> {
        match &self.manifests {
            Some(directory) => write_manifest(directory, manifest)
                .map_err(|message| format!("rydshift: {message}")),
            None => Err(format!(
                "rydshift: `{}` has functions that need an island, and this build has nowhere to keep how to build it",
                manifest.crate_name
            )),
        }
    }
}

impl rustc_driver::Callbacks for Callbacks {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        if tcx.dcx().has_errors().is_some() {
            return Compilation::Stop;
        }
        let backend = TypeScript { wasm: self.wasm };
        let mut analyzed = Analyzed::new(tcx);
        if let Some(links) = &self.links {
            match linked_library(links, tcx) {
                Ok(Some(library)) => analyzed = analyzed.linking(library),
                Ok(None) => {}
                Err(message) => {
                    tcx.dcx().err(format!("rydshift: {message}"));
                    self.failed = true;
                    return Compilation::Stop;
                }
            }
        }
        let resolved = analyzed
            .classify(&self.forced)
            .select(&backend.capabilities())
            .resolve();
        // A library is handed on to the binaries of its package, which are analysed after it.
        if let Some(links) = &self.links
            && tcx.entry_fn(()).is_none()
            && let Err(message) = write_library(
                links,
                tcx.crate_name(LOCAL_CRATE).as_str(),
                &resolved.library(),
            )
        {
            tcx.dcx().err(format!("rydshift: {message}"));
            self.failed = true;
            return Compilation::Stop;
        }
        let generated = resolved.generate(&backend);
        if generated.failure.is_some() {
            self.failed = true;
        }
        // A crate whose island cannot be built is not written: its code would load nothing.
        if let (false, Some(manifest)) = (self.failed, &generated.island)
            && let Err(message) = self.keep(manifest)
        {
            tcx.dcx().err(message);
            self.failed = true;
            return Compilation::Stop;
        }
        for file in generated.files {
            let (relative, code) = (file.path, file.code);
            let path = self.out.join(&relative);
            let written = path
                .parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(&path, code));
            if let Err(error) = written {
                tcx.dcx().err(format!(
                    "rydshift: cannot write {}: {error}",
                    path.display()
                ));
                self.failed = true;
            }
        }
        if self.failed {
            Compilation::Stop
        } else {
            self.after
        }
    }
}
