//! The numbering of the machine the driver runs on, which a crate analysed for it reads: what a
//! session of rustc over an empty crate evaluates the standard library's `libc` to.

use std::path::Path;

use rustc_driver::Compilation;
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;
use rydshift_ir::island::numbering::Numbering;

use super::super::super::toolchain::Toolchain;

/// What the session read.
struct Reading {
    numbering: Option<Result<Numbering, String>>,
}

impl rustc_driver::Callbacks for Reading {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        self.numbering = Some(crate::resolve::numbering::numbering(tcx));
        Compilation::Stop
    }
}

/// The machine's numbering, read in a directory made under `kept` and removed after.
pub(super) fn host_numbering(toolchain: &Toolchain, kept: &Path) -> Result<Numbering, String> {
    let directory = kept.join(format!("host-numbering-{}", std::process::id()));
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    let read = read_in(toolchain, &directory);
    if let Err(error) = std::fs::remove_dir_all(&directory) {
        let removal = format!("cannot remove {}: {error}", directory.display());
        return match read {
            Ok(_) => Err(removal),
            Err(message) => Err(format!("{message}\n{removal}")),
        };
    }
    read
}

/// The numbering rustc reads of an empty crate written in `directory`.
fn read_in(toolchain: &Toolchain, directory: &Path) -> Result<Numbering, String> {
    let root = directory.join("lib.rs");
    std::fs::write(&root, "")
        .map_err(|error| format!("cannot write {}: {error}", root.display()))?;
    let args = vec![
        "rustc".to_owned(),
        root.display().to_string(),
        "--crate-type=lib".to_owned(),
        "--crate-name=rydshift_host_numbering".to_owned(),
        "--edition=2021".to_owned(),
        "--sysroot".to_owned(),
        toolchain.sysroot().display().to_string(),
        "--out-dir".to_owned(),
        directory.display().to_string(),
    ];
    let mut reading = Reading { numbering: None };
    let code = rustc_driver::catch_with_exit_code(|| {
        rustc_driver::compiler_entrypoint(&args, &mut reading)
    });
    match reading.numbering {
        Some(numbering) => numbering,
        None => Err(format!(
            "rydshift: rustc analysed no empty crate for the machine, whose numbering an island takes ({code:?})"
        )),
    }
}
