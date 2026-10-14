//! The cargo rustc wrapper and the callbacks that emit TypeScript.

use std::path::{Path, PathBuf};
use std::process::{Command as Process, ExitCode};

use rustc_driver::Compilation;
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;

use super::island::{session, write_manifest};
use super::{CrateKind, ISLAND_ENV, MANIFESTS_ENV, OUT_ENV, PACKAGE_ENV, WASM_ENV};
use crate::codegen::traits::Backend;
use crate::codegen::typescript::{TypeScript, Wasm};
use crate::island::manifest::Manifest;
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
    if let (true, Some(manifest)) = (translated, std::env::var_os(ISLAND_ENV)) {
        return session::run(rustc_and_args.to_vec(), Path::new(&manifest));
    }
    match (translated, out) {
        (true, Some(out)) => {
            let callbacks = Callbacks {
                out,
                wasm,
                manifests: std::env::var_os(MANIFESTS_ENV).map(PathBuf::from),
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

pub(super) fn compile_file(file: &Path, kind: CrateKind, wasm: Wasm, out: &Path) -> ExitCode {
    let crate_type = match kind {
        CrateKind::Library => "lib",
        CrateKind::Binary => "bin",
    };
    let args = vec![
        "rustc".to_string(),
        file.display().to_string(),
        "--crate-type".to_string(),
        crate_type.to_string(),
        "--edition".to_string(),
        "2024".to_string(),
    ];
    let callbacks = Callbacks {
        out: out.to_path_buf(),
        wasm,
        manifests: None,
        after: Compilation::Stop,
        failed: false,
    };
    run_rustc(args, callbacks)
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
                "rydshift: `{}` has functions that need an island, which is built for a package: use `rydshift build`",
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
        let generated = Analyzed::new(tcx)
            .classify()
            .select(&backend.capabilities())
            .resolve()
            .generate(&backend);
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
