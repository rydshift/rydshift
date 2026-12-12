//! The C library and the unwinder an island links: wasi-libc, of a fork that builds for memory
//! addressed by 64 bits, and the WebAssembly unwinder of LLVM's libunwind, which a WASI program
//! that unwinds links and rustc ships for 32-bit targets alone.

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::Command as Process;

use super::fetch::Pinned;
use super::ran;
use crate::driver::jobs::jobs;

/// wasi-libc, of the fork that builds it for 64-bit memory.
pub(super) const WASI_LIBC: Pinned = Pinned {
    repository: "https://github.com/yagehu/wasi-libc",
    commit: "43d714d6aa51b23382579883eb8a50b0a000f33f",
    paths: &[],
};

/// What the fork lacks for threads, the start of a thread and the argument `thread-spawn` hands
/// it as wide as a pointer; for sockets, the calls and constants of WASI's second version, which
/// `SOCKETS` implements over the first's, and Linux's sizes of a Unix socket's address and of the
/// storage that holds any address; and for files, as Linux has them, the working directory, the
/// mode a file and a directory are created with, a file's whole status, and its mode and owner
/// set; and for the system, its processors: each of which the host is asked for through the module
/// `rydshift`.
pub(super) const PATCH: &str = include_str!("wasi-libc.patch");

/// The sockets of an island, which its host makes, written into the fork where the patch lists it.
pub(super) const SOCKETS: &str = include_str!("sockets.c");

/// The locks of an island's files, which its host takes, written in beside `SOCKETS`.
pub(super) const FILES: &str = include_str!("files.c");

/// The name of an island's host, written in beside `SOCKETS`.
pub(super) const SYSTEM: &str = include_str!("system.c");

/// The header included before each C file a build script compiles for an island, which keeps what
/// libraries that assume less of WASI would leave out.
pub(super) const FORCED: &str = include_str!("forced.h");

/// Where `FORCED` is under the prefix the C library is installed in.
const FORCED_PATH: [&str; 3] = ["include", "rydshift", "forced.h"];

/// LLVM's libunwind, at the release of the clang that compiles it, 23.1.4, whose unwinder defines
/// the tag the compiler's exceptions throw.
pub(super) const LIBUNWIND: Pinned = Pinned {
    repository: "https://github.com/llvm/llvm-project",
    commit: "7a941dfb2877a0b8cf30323fefa85ad019e0b0f5",
    paths: &["libunwind"],
};

/// The tools a C library for WebAssembly is built with: a clang that targets it, and LLVM's
/// archiver and its index, which read its objects.
pub(super) struct NativeTools {
    clang: OsString,
    archiver: OsString,
    indexer: OsString,
}

impl NativeTools {
    /// The tools the environment names, or those on the path.
    pub fn from_environment() -> NativeTools {
        let tool = |name: &str, default: &str| {
            std::env::var_os(name).unwrap_or_else(|| OsString::from(default))
        };
        NativeTools {
            clang: tool("RYDSHIFT_CLANG", "clang"),
            archiver: tool("RYDSHIFT_LLVM_AR", "llvm-ar"),
            indexer: tool("RYDSHIFT_LLVM_RANLIB", "llvm-ranlib"),
        }
    }
}

impl NativeTools {
    /// What a build script that compiles C for the target `name`, which clang knows as `triple`,
    /// is told: these tools, against the C library installed in `prefix`, with threads where
    /// `threads` says. cc reads a variable named for the target before the machine's own, so a
    /// build script compiling for the machine keeps the machine's compiler and flags.
    pub fn for_target(
        &self,
        name: &str,
        triple: &str,
        prefix: &Path,
        threads: bool,
    ) -> Vec<(String, OsString)> {
        let named = |variable: &str| format!("{variable}_{}", name.replace('-', "_"));
        let mut flags = OsString::from(format!("--target={triple} --sysroot="));
        flags.push(prefix);
        if threads {
            flags.push(" -pthread");
        }
        flags.push(" -include ");
        flags.push(
            FORCED_PATH
                .iter()
                .fold(prefix.to_path_buf(), |path, part| path.join(part)),
        );
        vec![
            (named("CC"), self.clang.clone()),
            (named("AR"), self.archiver.clone()),
            (named("RANLIB"), self.indexer.clone()),
            (named("CFLAGS"), flags),
        ]
    }
}

/// What an environment says of the machine's own programs, the flags a C compiler takes and where
/// its headers and libraries are, which a build for an island's target takes none of.
const OF_THE_MACHINE: &[&str] = &[
    "ASMFLAGS",
    "CCC_OVERRIDE_OPTIONS",
    "CFLAGS",
    "CMAKE_BUILD_TYPE",
    "CMAKE_PREFIX_PATH",
    "CMAKE_TOOLCHAIN_FILE",
    "COMPILER_PATH",
    "CPATH",
    "CPPFLAGS",
    "C_INCLUDE_PATH",
    "LDFLAGS",
    "LIBRARY_PATH",
    "MACOSX_DEPLOYMENT_TARGET",
    "SDKROOT",
];

/// `program`, which builds for an island's target whatever the environment builds for.
fn cross(program: impl AsRef<OsStr>) -> Process {
    let mut process = Process::new(program);
    for variable in OF_THE_MACHINE {
        process.env_remove(variable);
    }
    process
}

/// Applies what the fork lacks to its source at `source`.
pub(super) fn patch(source: &Path, work: &Path) -> Result<(), String> {
    let file = work.join("wasi-libc.patch");
    std::fs::write(&file, PATCH)
        .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
    let mut apply = Process::new("git");
    apply.arg("apply").arg(&file).current_dir(source);
    ran(
        apply,
        "`git apply` of what wasi-libc lacks for 64-bit threads and sockets",
    )?;
    for (name, text) in [
        ("rydshift_sockets.c", SOCKETS),
        ("rydshift_files.c", FILES),
        ("rydshift_system.c", SYSTEM),
    ] {
        let file = source.join("libc-bottom-half").join("sources").join(name);
        std::fs::write(&file, text)
            .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
    }
    Ok(())
}

/// Builds wasi-libc of `source` for `triple` in `build`, and installs it in `prefix`, whose
/// `lib/<triple>` then holds its libraries and start files.
pub(super) fn build_libc(
    tools: &NativeTools,
    source: &Path,
    build: &Path,
    prefix: &Path,
    triple: &str,
) -> Result<(), String> {
    std::fs::create_dir_all(build)
        .map_err(|error| format!("cannot create {}: {error}", build.display()))?;
    // The compiler's builtins are linked only into shared libraries and tests, which are not
    // built: an empty archive stands for them, so nothing is downloaded.
    let builtins = build.join("builtins.a");
    let mut empty = Process::new(&tools.archiver);
    empty.arg("rc").arg(&builtins);
    ran(empty, "LLVM's archiver")?;
    let define = |name: &str, value: &dyn AsRef<OsStr>| {
        let mut definition = OsString::from(format!("-D{name}="));
        definition.push(value.as_ref());
        definition
    };
    let mut configure = cross("cmake");
    configure
        .arg("-S")
        .arg(source)
        .arg("-B")
        .arg(build)
        .arg(define("CMAKE_C_COMPILER", &tools.clang))
        .arg(define("CMAKE_AR", &tools.archiver))
        .arg(define("CMAKE_RANLIB", &tools.indexer))
        .arg(define("TARGET_TRIPLE", &triple))
        .arg(define("BUILD_TESTS", &"OFF"))
        .arg(define("BUILD_SHARED", &"OFF"))
        .arg(define("BUILTINS_LIB", &builtins))
        .arg(define("CMAKE_INSTALL_PREFIX", &prefix));
    ran(
        configure,
        &format!("cmake's configuration of wasi-libc for {triple}"),
    )?;
    let jobs = jobs()?;
    let mut compile = cross("cmake");
    compile
        .arg("--build")
        .arg(build)
        .args(["--parallel", &jobs.to_string()]);
    ran(compile, &format!("cmake's build of wasi-libc for {triple}"))?;
    let mut install = cross("cmake");
    install.arg("--install").arg(build);
    ran(
        install,
        &format!("cmake's install of wasi-libc for {triple}"),
    )?;
    let forced = FORCED_PATH
        .iter()
        .fold(prefix.to_path_buf(), |path, part| path.join(part));
    let directory = forced.parent().unwrap_or(prefix);
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    std::fs::write(&forced, FORCED)
        .map_err(|error| format!("cannot write {}: {error}", forced.display()))
}

/// Builds the WebAssembly unwinder of `libunwind`, LLVM's source of it, for `triple` against the
/// C library in `prefix`, and puts it beside that library.
pub(super) fn build_libunwind(
    tools: &NativeTools,
    libunwind: &Path,
    prefix: &Path,
    build: &Path,
    triple: &str,
) -> Result<(), String> {
    std::fs::create_dir_all(build)
        .map_err(|error| format!("cannot create {}: {error}", build.display()))?;
    let object = build.join("Unwind-wasm.o");
    let mut compile = cross(&tools.clang);
    compile
        .arg(format!("--target={triple}"))
        .arg(format!("--sysroot={}", prefix.display()))
        .args(["-std=c23", "-O2", "-DNDEBUG", "-fwasm-exceptions"])
        // A static library's symbols are the program's own: none is exported from it.
        .args(["-D_LIBUNWIND_HIDE_SYMBOLS", "-D_LIBUNWIND_IS_NATIVE_ONLY"])
        .arg(format!("-I{}", libunwind.join("include").display()))
        .arg("-c")
        .arg(libunwind.join("src").join("Unwind-wasm.c"))
        .arg("-o")
        .arg(&object);
    ran(
        compile,
        &format!("clang's compilation of libunwind for {triple}"),
    )?;
    let library = prefix.join("lib").join(triple).join("libunwind.a");
    let mut archive = Process::new(&tools.archiver);
    archive.arg("rc").arg(&library).arg(&object);
    ran(archive, "LLVM's archiver")
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::Path;

    use super::{NativeTools, OF_THE_MACHINE, cross};

    #[test]
    fn a_build_script_compiles_c_with_the_forced_header_and_threads_where_the_target_has_them() {
        let tools = NativeTools {
            clang: OsString::from("clang"),
            archiver: OsString::from("llvm-ar"),
            indexer: OsString::from("llvm-ranlib"),
        };
        let prefix = Path::new("/islands/libc");
        let flags = |threads| {
            tools
                .for_target(
                    "wasm64-wasip1-threads",
                    "wasm64-wasip1-threads",
                    prefix,
                    threads,
                )
                .into_iter()
                .find(|(name, _)| name == "CFLAGS_wasm64_wasip1_threads")
                .map(|(_, value)| value)
        };
        assert_eq!(
            flags(true),
            Some(OsString::from(
                "--target=wasm64-wasip1-threads --sysroot=/islands/libc -pthread -include /islands/libc/include/rydshift/forced.h"
            ))
        );
        assert_eq!(
            flags(false),
            Some(OsString::from(
                "--target=wasm64-wasip1-threads --sysroot=/islands/libc -include /islands/libc/include/rydshift/forced.h"
            ))
        );
    }

    #[test]
    fn a_build_for_the_target_takes_no_flags_of_the_machine() {
        let process = cross("cmake");
        let removed: Vec<_> = process
            .get_envs()
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| name.to_os_string())
            .collect();
        assert_eq!(removed, OF_THE_MACHINE);
        assert!(removed.contains(&"CFLAGS".into()));
        assert!(removed.contains(&"LDFLAGS".into()));
    }
}
