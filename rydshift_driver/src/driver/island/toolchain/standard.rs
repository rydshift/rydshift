//! The standard library of a target rustc lacks, compiled once for each way a program panics into
//! a sysroot of its own, which an island of that target is compiled against.

use std::path::Path;
use std::process::Stdio;

use rydshift_ir::translation::{Panics, Strategy};
use serde::Deserialize;

use super::super::super::toolchain::Toolchain;
use super::super::panics::flags;
use super::placed;
use super::tables::GROUP_CFG;

/// The crate the sysroot is compiled for: `proc_macro`, which stands on `std`, so the sysroot
/// holds both, as Rust's own does.
pub(super) const SYSROOT_ROOT: &str = "proc_macro";

/// What cargo says of a crate it compiled, of which the files are kept.
#[derive(Deserialize)]
struct Message {
    reason: String,
    #[serde(default)]
    filenames: Vec<String>,
}

/// A target the standard library is compiled for: its name, the file that specifies it, and
/// where the C library it links is, unless it is the machine's own.
pub(super) struct CompiledFor<'target> {
    pub triple: &'target str,
    pub specification: &'target Path,
    pub native: Option<&'target Path>,
}

/// Compiles the standard library of `library` for `target`, to panic as `panics` says, in
/// `work`, and puts what makes it up into `sysroot`.
pub(super) fn build_sysroot(
    toolchain: &Toolchain,
    library: &Path,
    (target, table_group): (&CompiledFor<'_>, &str),
    panics: Panics,
    work: &Path,
    sysroot: &Path,
) -> Result<(), String> {
    let CompiledFor {
        triple,
        specification,
        native,
    } = *target;
    let mut rust_flags = vec![
        "-Zforce-unstable-if-unmarked".to_owned(),
        // The island's hashbrown reads the groups the crate's target reads.
        "--cfg".to_owned(),
        format!("{GROUP_CFG}=\"{table_group}\""),
    ];
    rust_flags.extend(native.map(|native| format!("-Lnative={}", native.display())));
    rust_flags.extend(flags(panics).iter().map(|flag| (*flag).to_owned()));
    rust_flags.extend(placed::flags(library));
    let mut cargo = toolchain.cargo();
    // The library's own configuration replaces crates.io with its vendored crates, and cargo
    // reads it from where it runs. A target without dynamic linking has no `dylib`, so the root
    // is compiled as the rlib alone, as `-Zbuild-std` compiles it.
    cargo
        .current_dir(library)
        .args([
            "rustc",
            "--offline",
            "--release",
            "-p",
            SYSROOT_ROOT,
            "--crate-type",
            "rlib",
        ])
        // The standard library is a dependency of the island, whose lints cargo caps as
        // `-Zbuild-std` does. The profile caps them for the crates compiled and not for what
        // cargo asks rustc of the target, which reads rustc's warnings.
        .args(["-Zprofile-rustflags", "--config"])
        .arg("profile.release.rustflags=[\"--cap-lints=allow\"]")
        .arg("-Zjson-target-spec")
        .arg("--target")
        .arg(specification)
        .arg("--target-dir")
        .arg(work)
        .args(["--message-format", "json-render-diagnostics"])
        .env("CARGO_ENCODED_RUSTFLAGS", rust_flags.join("\u{1f}"))
        .env_remove("RUSTFLAGS")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .stderr(Stdio::inherit());
    if panics == Panics::Throw {
        cargo.args(["--features", "std/panic-unwind"]);
    }
    let output = cargo.output().map_err(|error| {
        format!("rydshift: cannot run cargo to build the island's standard library: {error}")
    })?;
    if !output.status.success() {
        return Err(format!(
            "rydshift: the standard library of {triple} could not be built to panic as `{}`",
            panics.as_text()
        ));
    }
    let directory = sysroot.join("lib").join("rustlib").join(triple).join("lib");
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let message: Message = serde_json::from_str(line).map_err(|error| {
            format!("rydshift: cargo said of the island's standard library what is no message of its: {error}")
        })?;
        if message.reason != "compiler-artifact" {
            continue;
        }
        // Each crate is its metadata and the rlib of the same name beside it. Cargo also names
        // the root crate's rlib where it puts it for the build, as a stub with no metadata
        // beside it.
        for metadata in message.filenames.iter().map(Path::new).filter(|file| {
            file.extension()
                .is_some_and(|extension| extension == "rmeta")
        }) {
            for file in [metadata.to_path_buf(), metadata.with_extension("rlib")] {
                let Some(name) = file.file_name() else {
                    continue;
                };
                std::fs::copy(&file, directory.join(name))
                    .map_err(|error| format!("cannot copy {}: {error}", file.display()))?;
            }
        }
    }
    placed::link_source(toolchain, sysroot)
}
