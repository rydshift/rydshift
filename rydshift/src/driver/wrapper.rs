//! The cargo rustc wrapper and the callbacks that emit TypeScript.

use std::path::{Path, PathBuf};
use std::process::{Command as Process, ExitCode};

use rustc_driver::Compilation;
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;

use super::{CrateKind, OUT_ENV, PACKAGE_ENV, WASM_ENV};
use crate::codegen::traits::Backend;
use crate::codegen::typescript::{TypeScript, Wasm};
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
    match (translates(rustc_args), out) {
        (true, Some(out)) => run_rustc(rustc_and_args.to_vec(), out, wasm, Compilation::Continue),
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
    run_rustc(args, out.to_path_buf(), wasm, Compilation::Stop)
}

fn run_rustc(mut args: Vec<String>, out: PathBuf, wasm: Wasm, after: Compilation) -> ExitCode {
    args.push("-Zno-steal-thir".to_string());
    let mut callbacks = Callbacks {
        out,
        wasm,
        after,
        failed: false,
    };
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
    after: Compilation,
    failed: bool,
}

impl rustc_driver::Callbacks for Callbacks {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        if tcx.dcx().has_errors().is_some() {
            return Compilation::Stop;
        }
        let backend = TypeScript { wasm: self.wasm };
        let (files, failure) = Analyzed::new(tcx)
            .classify()
            .select(&backend.capabilities())
            .resolve()
            .generate(&backend)
            .into_parts();
        if failure.is_some() {
            self.failed = true;
        }
        for file in files {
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
