//! What an island is compiled with: the target's specification, the standard library compiled for
//! it once for each way a program panics, with hash tables of the driver's (`tables`), and, where
//! rustc lacks the target, the C library and unwinder it links. The driver makes them the first
//! time a build needs them, once for the rustc it is built against, under the launcher's home or
//! where `RYDSHIFT_ISLAND_TOOLCHAIN` says. Each is made in a directory of its own and put in place
//! whole, so a build that stops part way, or one that runs beside it, leaves nothing half made.

mod bindings;
mod directories;
mod fetch;
mod host_errors;
mod host_numbering;
mod libc;
mod numbering;
mod placed;
mod process;
pub(in crate::driver) mod provided;
mod second;
pub(in crate::driver) mod spec;
mod standard;
mod tables;
mod unix_fs;
mod unix_net;
mod unix_shared;

pub(in crate::driver::island) use numbering::{libc_constants, read_numbering};
pub(in crate::driver::island) use tables::TABLES;

use std::ffi::OsString;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use rustc_target::json::ToJson;
use rydshift_ir::TableGroup;
use rydshift_ir::backend::IslandTarget;
use rydshift_ir::island::numbering::Numbering;
use rydshift_ir::plugin::home;
use rydshift_ir::translation::{Panics, Strategy};

use super::super::toolchain::Toolchain;
use directories::{copied, made_whole, unchecked, vendored};
use fetch::{Pinned, fetch};
use libc::{
    FILES, FORCED, LIBUNWIND, NativeTools, PATCH, SOCKETS, SYSTEM, WASI_LIBC, build_libc,
    build_libunwind, patch,
};
use standard::{CompiledFor, SYSROOT_ROOT, build_sysroot};

/// Names where the island toolchains are kept, in place of the launcher's home.
const TOOLCHAIN_ENV: &str = "RYDSHIFT_ISLAND_TOOLCHAIN";

/// What an island of one target is compiled with.
pub(super) struct IslandToolchain {
    root: PathBuf,
    /// The target as its specification names it, which its standard library is kept under.
    name: String,
    /// Where the C library, its start files and the unwinder are where rustc lacks the target;
    /// one rustc has links the machine's own.
    native: Option<PathBuf>,
    /// Where the C library is installed, headers and all, where rustc lacks the target.
    c_library: Option<PathBuf>,
}

impl IslandToolchain {
    /// The file that specifies the target to rustc, named as the target is.
    pub fn specification(&self) -> PathBuf {
        self.root.join(format!("{}.json", self.name))
    }

    /// The target as its specification names it, which cargo builds into a directory of.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where the C library, its start files and the unwinder are, unless they are the machine's.
    pub fn native(&self) -> Option<&Path> {
        self.native.as_deref()
    }

    /// The sysroot whose standard library panics as `panics` says.
    pub fn sysroot(&self, panics: Panics) -> PathBuf {
        self.root.join("sysroots").join(panics.as_text())
    }

    /// What a build script that compiles C for the island is told, which clang knows as
    /// `triple`, with threads where `threads` says. A target rustc has is the machine under
    /// another name, whose own compiler and libraries a build script finds as for the machine.
    pub fn c_environment(&self, triple: &str, threads: bool) -> Vec<(String, OsString)> {
        match &self.c_library {
            Some(prefix) => {
                NativeTools::from_environment().for_target(&self.name, triple, prefix, threads)
            }
            None => vec![("PKG_CONFIG_ALLOW_CROSS".to_owned(), OsString::from("1"))],
        }
    }
}

/// Runs `command`, which is `what`, to its end, with what it printed where it failed.
fn ran(mut command: Process, what: &str) -> Result<(), String> {
    let output = command
        .output()
        .map_err(|error| format!("rydshift: cannot run {what}: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "rydshift: {what} failed:\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

/// Where the island toolchains of the rustc the driver is built against are kept.
fn kept(toolchain: &Toolchain) -> Result<PathBuf, String> {
    let root = match std::env::var_os(TOOLCHAIN_ENV) {
        Some(root) => PathBuf::from(root),
        None => home()?.join("islands"),
    };
    // What is kept is the rustc's, by its version and commit, and of the sources it is made of,
    // and names its panics from where the toolchain's source is.
    let version: String = rustc_interface::util::rustc_version_str()
        .unwrap_or("unversioned")
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '.' || character == '-' {
                character
            } else {
                '_'
            }
        })
        .collect();
    let mut sources = DefaultHasher::new();
    (toolchain.library(), placed::flags(Path::new(""))).hash(&mut sources);
    for pinned in [&WASI_LIBC, &LIBUNWIND] {
        (pinned.repository, pinned.commit, pinned.paths).hash(&mut sources);
    }
    PATCH.hash(&mut sources);
    SOCKETS.hash(&mut sources);
    FILES.hash(&mut sources);
    SYSTEM.hash(&mut sources);
    FORCED.hash(&mut sources);
    SYSROOT_ROOT.hash(&mut sources);
    host_errors::PATCHED.hash(&mut sources);
    numbering::hash_numbering(&mut sources);
    tables::patched(&mut sources);
    unix_shared::SHARED.hash(&mut sources);
    (
        unix_fs::EDITS,
        unix_fs::OWNERS,
        unix_fs::LOCKS,
        unix_fs::PLATFORM_SOURCE,
    )
        .hash(&mut sources);
    (unix_net::EDITS, unix_net::HOP_LIMITS, unix_net::LIBC).hash(&mut sources);
    (second::EDITS, second::PATHS).hash(&mut sources);
    (
        process::EDITS,
        process::PROCESS_SOURCE,
        process::PIPE_SOURCE,
    )
        .hash(&mut sources);
    Ok(root.join(format!("{version}-{:016x}", sources.finish())))
}

/// The sources every island toolchain is made of, made once: wasi-libc with what it lacks
/// applied, LLVM's libunwind, and the toolchain's standard library with its bindings of WASI as
/// wide as the target's pointers and the kinds and texts of its errors the host's. Each numbering
/// numbers a copy of them (`numbering`).
fn sources(toolchain: &Toolchain, kept: &Path) -> Result<PathBuf, String> {
    let sources = kept.join("sources");
    made_whole(&sources, |partial| {
        let fetched = |pinned: &Pinned, name: &str| {
            let directory = partial.join(name);
            fetch(pinned, &directory).map(|()| directory)
        };
        let libc = fetched(&WASI_LIBC, "wasi-libc")?;
        patch(&libc, partial)?;
        fetched(&LIBUNWIND, "llvm")?;
        let library = partial.join("library");
        copied(&toolchain.library(), &library)?;
        widen_bindings(&library, &libc)?;
        tables::tabled(&library)?;
        host_errors::hosted(&library)?;
        second::second(&library)?;
        process::hosted(&library)?;
        unix_fs::unix_files(&library)?;
        unix_net::unix_sockets(&library)?;
        unix_shared::shared(&library)
    })?;
    Ok(sources)
}

/// The standard library every island toolchain of a target rustc has is made of, made once: the
/// toolchain's, with the driver's hash tables. Its WASI changes are of no such target.
fn native_sources(toolchain: &Toolchain, kept: &Path) -> Result<PathBuf, String> {
    let sources = kept.join("native-sources");
    made_whole(&sources, |partial| {
        let library = partial.join("library");
        copied(&toolchain.library(), &library)?;
        tables::tabled(&library)
    })?;
    Ok(sources)
}

/// Makes the bindings of WASI in `library`, the standard library's source, as wide as the
/// target's pointers, by what the C library of `libc` declares.
fn widen_bindings(library: &Path, libc: &Path) -> Result<(), String> {
    let bindings = vendored(library, "wasip1")?;
    let read = |path: &Path| {
        std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))
    };
    let generated = bindings.join("src").join("lib_generated.rs");
    let declared = libc
        .join("libc-bottom-half")
        .join("sources")
        .join("__wasilibc_real.c");
    let widened = bindings::widened(&read(&generated)?, &read(&declared)?)?;
    std::fs::write(&generated, widened)
        .map_err(|error| format!("cannot write {}: {error}", generated.display()))?;
    unchecked(&bindings)
}

/// What an island for `target`, with atomics of `atomic_width` bits at the widest, hash tables
/// that read groups of `table_group` and a C library numbered as `numbering` says, is compiled
/// with: made the first time it is asked for. A target rustc has links the machine's own C library,
/// which numbers as the machine does.
pub(super) fn island_toolchain(
    toolchain: &Toolchain,
    target: &IslandTarget,
    (atomic_width, table_group, numbering): (u64, TableGroup, &Numbering),
) -> Result<IslandToolchain, String> {
    match &target.widens {
        Some(base) => widened_toolchain(
            toolchain,
            target,
            base,
            (atomic_width, table_group, numbering),
        ),
        None => native_toolchain(toolchain, target, (atomic_width, table_group)),
    }
}

/// Builds the standard library of `library` for `compiled` into a sysroot of `made` for each way
/// a program panics, in `build`.
fn sysroots(
    toolchain: &Toolchain,
    library: &Path,
    (compiled, group): (&CompiledFor<'_>, &str),
    build: &Path,
    made: &IslandToolchain,
) -> Result<(), String> {
    for panics in Panics::ALL {
        build_sysroot(
            toolchain,
            library,
            (compiled, group),
            *panics,
            &build.join(format!("std-{}", panics.as_text())),
            &made.sysroot(*panics),
        )?;
    }
    std::fs::remove_dir_all(build)
        .map_err(|error| format!("cannot remove {}: {error}", build.display()))
}

/// What an island for `target`, which widens `base`, is compiled with.
fn widened_toolchain(
    toolchain: &Toolchain,
    target: &IslandTarget,
    base: &str,
    (atomic_width, table_group, numbering): (u64, TableGroup, &Numbering),
) -> Result<IslandToolchain, String> {
    let kept = kept(toolchain)?;
    let group = tables::group_cfg(table_group);
    let mut numbered = DefaultHasher::new();
    numbering.island().hash(&mut numbered);
    let root = kept.join(format!(
        "{}-atomics-{atomic_width}-{group}-{:016x}",
        target.triple,
        numbered.finish()
    ));
    let native = |root: &Path| root.join("libc").join("lib").join(&target.triple);
    let island = IslandToolchain {
        native: Some(native(&root)),
        c_library: Some(root.join("libc")),
        root,
        name: target.triple.clone(),
    };
    if island.root.is_dir() {
        return Ok(island);
    }
    eprintln!(
        "note: building what islands for {} are compiled with, once for this rustc",
        target.triple
    );
    let sources = sources(toolchain, &kept)?;
    let numbered = numbering::numbered_sources(&sources, &kept, numbering)?;
    let tools = NativeTools::from_environment();
    made_whole(&island.root, |partial| {
        let made = IslandToolchain {
            root: partial.to_path_buf(),
            name: target.triple.clone(),
            native: Some(native(partial)),
            c_library: Some(partial.join("libc")),
        };
        let specification = spec::widened(target, base, atomic_width)?;
        let file = made.specification();
        std::fs::write(&file, specification.to_string())
            .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
        numbering::write_numbering(partial, numbering)?;
        let build = partial.join("build");
        let prefix = partial.join("libc");
        build_libc(
            &tools,
            &numbered.join("wasi-libc"),
            &build.join("libc"),
            &prefix,
            &target.triple,
        )?;
        build_libunwind(
            &tools,
            &sources.join("llvm").join("libunwind"),
            &prefix,
            &build.join("unwind"),
            &target.triple,
        )?;
        let compiled = CompiledFor {
            triple: &target.triple,
            specification: &file,
            native: made.native(),
        };
        sysroots(
            toolchain,
            &numbered.join("library"),
            (&compiled, group),
            &build,
            &made,
        )
    })?;
    Ok(island)
}

/// What an island for `target`, a machine rustc has, is compiled with: rustc's specification of
/// it with atomics of `atomic_width` bits at the widest, named for them, and the standard library
/// with the driver's hash tables, which links the machine's own C library.
fn native_toolchain(
    toolchain: &Toolchain,
    target: &IslandTarget,
    (atomic_width, table_group): (u64, TableGroup),
) -> Result<IslandToolchain, String> {
    let kept = kept(toolchain)?;
    let group = tables::group_cfg(table_group);
    let name = format!("{}-atomics-{atomic_width}", target.triple);
    let island = IslandToolchain {
        root: kept.join(format!("{name}-{group}")),
        name: name.clone(),
        native: None,
        c_library: None,
    };
    if island.root.is_dir() {
        return Ok(island);
    }
    eprintln!(
        "note: building what islands for {} are compiled with, once for this rustc",
        target.triple
    );
    let sources = native_sources(toolchain, &kept)?;
    made_whole(&island.root, |partial| {
        let made = IslandToolchain {
            root: partial.to_path_buf(),
            name: name.clone(),
            native: None,
            c_library: None,
        };
        let mut specification = spec::known(&target.triple)?.to_json();
        let Some(fields) = specification.as_object_mut() else {
            return Err(format!(
                "rydshift: rustc's specification of `{}` is not an object",
                target.triple
            ));
        };
        fields.insert("max-atomic-width".to_owned(), atomic_width.into());
        let file = made.specification();
        std::fs::write(&file, specification.to_string())
            .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
        let compiled = CompiledFor {
            triple: &name,
            specification: &file,
            native: made.native(),
        };
        sysroots(
            toolchain,
            &sources.join("library"),
            (&compiled, group),
            &partial.join("build"),
            &made,
        )
    })?;
    Ok(island)
}
