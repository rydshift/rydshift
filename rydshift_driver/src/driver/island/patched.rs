//! Crates whose WASI code assumes less of the system than an island's host gives, compiled for a
//! widened WASI target as they are for unix: mio wakes a thread waiting on its poll through a
//! pipe, as unix's `poll(2)` selector does, and tokio's I/O driver is woken through it; tokio's
//! networking, files and threads are those of the second version of WASI, whose sockets the island
//! has, and its TCP stream has a descriptor; dirs-sys finds the home directory and the user's
//! directories as on unix; wasmtime is given the platform it asks an embedder for; rustix has
//! `nice`; ring reads its randomness through getrandom; and rustls-platform-verifier trusts the
//! system's certificates, which rustls-native-certs reads where openssl-probe finds them on Linux
//! (their manifests are `copies.rs`'s). Each text replaced is held to be in its file as often as it
//! says, so a version written otherwise is refused rather than compiled as it is.

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{Injection, Position};

use super::random::{crate_root, widened_wasi};
use super::session::value_of;

/// A text of a file under a crate's root directory, how often the file holds it, and what it
/// becomes.
#[derive(Hash)]
pub(super) struct Replacement {
    pub file: &'static [&'static str],
    pub from: &'static str,
    pub to: &'static str,
    pub times: usize,
}

pub(super) const fn once(
    file: &'static [&'static str],
    from: &'static str,
    to: &'static str,
) -> Replacement {
    Replacement {
        file,
        from,
        to,
        times: 1,
    }
}

/// Mio's waker, which another thread wakes a poll through, and the pipe it is made of.
const MIO: [Replacement; 10] = [
    once(
        &["lib.rs"],
        "#[cfg(not(any(target_os = \"horizon\", target_os = \"wasi\")))]\nmod waker;",
        "#[cfg(not(target_os = \"horizon\"))]\nmod waker;",
    ),
    once(
        &["lib.rs"],
        "#[cfg(not(any(target_os = \"horizon\", target_os = \"wasi\")))]\npub use waker::Waker;",
        "#[cfg(not(target_os = \"horizon\"))]\npub use waker::Waker;",
    ),
    Replacement {
        file: &["poll.rs"],
        from: "#[cfg(all(debug_assertions, not(any(target_os = \"wasi\", target_os = \"horizon\"))))]",
        to: "#[cfg(all(debug_assertions, not(target_os = \"horizon\")))]",
        times: 6,
    },
    once(
        &["sys", "unix", "mod.rs"],
        "        all(target_os = \"wasi\", target_env = \"p1\")\n    ), path = \"waker/pipe.rs\")]\n    #[cfg_attr(any(target_os = \"horizon\", all(target_os = \"wasi\", not(target_env = \"p1\"))), path = \"waker/single_threaded.rs\")]",
        "        target_os = \"wasi\"\n    ), path = \"waker/pipe.rs\")]\n    #[cfg_attr(target_os = \"horizon\", path = \"waker/single_threaded.rs\")]",
    ),
    once(
        &["sys", "unix", "mod.rs"],
        "            target_os = \"cygwin\",\n        ),\n        not(target_os = \"hermit\"),\n        not(target_os = \"wasi\"),\n    ))]\n    pub(crate) mod pipe;",
        "            target_os = \"cygwin\",\n            target_os = \"wasi\",\n        ),\n        not(target_os = \"hermit\"),\n    ))]\n    pub(crate) mod pipe;",
    ),
    once(
        &["sys", "unix", "pipe.rs"],
        "    Ok(fds)\n}",
        "    #[cfg(target_os = \"wasi\")]\n    unsafe {\n        extern \"C\" {\n            fn pipe2(fds: *mut RawFd, flags: libc::c_int) -> libc::c_int;\n        }\n        if pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK) != 0 {\n            return Err(io::Error::last_os_error());\n        }\n    }\n\n    Ok(fds)\n}",
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "    #[cfg(not(any(target_os = \"horizon\", target_os = \"wasi\")))]\n    pub fn wake(&self, token: Token) -> io::Result<()> {\n        self.state.wake(token)",
        "    #[cfg(not(target_os = \"horizon\"))]\n    pub fn wake(&self, token: Token) -> io::Result<()> {\n        self.state.wake(token)",
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "    #[cfg(not(any(target_os = \"horizon\", target_os = \"wasi\")))]\n    pub fn wake(&self, token: Token) -> io::Result<()> {\n        self.pending_wake_token",
        "    #[cfg(not(target_os = \"horizon\"))]\n    pub fn wake(&self, token: Token) -> io::Result<()> {\n        self.pending_wake_token",
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "#[cfg(not(any(target_os = \"wasi\", target_os = \"horizon\")))]\n#[derive(Debug)]\npub(crate) struct Waker {",
        "#[cfg(not(target_os = \"horizon\"))]\n#[derive(Debug)]\npub(crate) struct Waker {",
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "#[cfg(not(any(target_os = \"wasi\", target_os = \"horizon\")))]\nimpl Waker {",
        "#[cfg(not(target_os = \"horizon\"))]\nimpl Waker {",
    ),
];

/// Tokio's features of WebAssembly that WASI's second version has, its I/O driver's waker, what it
/// leaves out on WASI alone, and the descriptor of a TCP stream, which `socket2` reads the
/// options of what it keeps in.
const TOKIO: [Replacement; 7] = [
    once(
        &["lib.rs"],
        "    not(tokio_unstable),\n    target_family = \"wasm\",\n    not(target_os = \"emscripten\"),\n",
        "    not(tokio_unstable),\n    target_family = \"wasm\",\n    not(target_os = \"emscripten\"),\n    not(target_os = \"wasi\"),\n",
    ),
    once(
        &["runtime", "io", "driver.rs"],
        "    #[cfg(not(target_os = \"wasi\"))]\n    waker: mio::Waker,",
        "    waker: mio::Waker,",
    ),
    once(
        &["runtime", "io", "driver.rs"],
        "        #[cfg(not(target_os = \"wasi\"))]\n        let waker = mio::Waker::new(",
        "        let waker = mio::Waker::new(",
    ),
    once(
        &["runtime", "io", "driver.rs"],
        "            #[cfg(not(target_os = \"wasi\"))]\n            waker,\n",
        "            waker,\n",
    ),
    once(
        &["runtime", "io", "driver.rs"],
        "        #[cfg(not(target_os = \"wasi\"))]\n        self.waker.wake()",
        "        self.waker.wake()",
    ),
    once(
        &["macros", "cfg.rs"],
        "macro_rules! cfg_not_wasi {\n    ($($item:item)*) => {\n        $(\n            #[cfg(not(target_os = \"wasi\"))]\n            $item",
        "macro_rules! cfg_not_wasi {\n    ($($item:item)*) => {\n        $(\n            $item",
    ),
    once(
        &["net", "tcp", "stream.rs"],
        "#[cfg(all(tokio_unstable, target_os = \"wasi\"))]\nmod sys {",
        "#[cfg(target_os = \"wasi\")]\nmod sys {",
    ),
];

/// dirs-sys's home directory, which is the standard library's, and the user's directories, read
/// as unix reads them.
const DIRS_SYS: [Replacement; 4] = [
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(target_os = \"redox\")))]\npub use self::target_unix_not_redox::home_dir;",
        "#[cfg(all(unix, not(target_os = \"redox\")))]\npub use self::target_unix_not_redox::home_dir;\n\n#[cfg(target_os = \"wasi\")]\npub fn home_dir() -> Option<PathBuf> {\n    std::env::home_dir()\n}",
    ),
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(any(target_os = \"macos\", target_os = \"ios\"))))]\nmod xdg_user_dirs;",
        "#[cfg(any(target_os = \"wasi\", all(unix, not(any(target_os = \"macos\", target_os = \"ios\")))))]\nmod xdg_user_dirs;",
    ),
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(any(target_os = \"macos\", target_os = \"ios\"))))]\nmod target_unix_not_mac {",
        "#[cfg(any(target_os = \"wasi\", all(unix, not(any(target_os = \"macos\", target_os = \"ios\")))))]\nmod target_unix_not_mac {",
    ),
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(any(target_os = \"macos\", target_os = \"ios\"))))]\npub use self::target_unix_not_mac::{user_dir, user_dirs};",
        "#[cfg(any(target_os = \"wasi\", all(unix, not(any(target_os = \"macos\", target_os = \"ios\")))))]\npub use self::target_unix_not_mac::{user_dir, user_dirs};",
    ),
];

/// Wasmtime's defaults for a platform without virtual memory, which an island keeps where it is
/// given the layer of its own wasmtime needs for its features that map memory: no reservation, and
/// so the allocator's memory for each instance's.
const WASMTIME: [Replacement; 1] = [once(
    &["config.rs"],
    "            if !cfg!(has_virtual_memory) {\n                tunables.memory_reservation = 0;",
    "            if !cfg!(has_virtual_memory) || cfg!(target_os = \"wasi\") {\n                tunables.memory_reservation = 0;",
)];

/// Wasmtime's platform, which it asks its embedder for on a system it has no layer of its own for,
/// written at the end of its root; and the virtual memory that platform gives, which its pooling
/// allocator, its shared memories and its stacks of stack switching map their memory with.
const WASMTIME_PLATFORM: &str = include_str!("wasmtime_platform.rs.txt");
const WASMTIME_FLAGS: [&str; 2] = ["--cfg", "has_virtual_memory"];

/// rustix's `nice`, which the island's C library has and WASI's has not.
const RUSTIX: [Replacement; 3] = [
    once(
        &["process", "mod.rs"],
        "#[cfg(not(any(target_os = \"fuchsia\", target_os = \"vita\", target_os = \"wasi\")))]\n// WASI doesn't have [gs]etpriority.\nmod priority;",
        "#[cfg(not(any(target_os = \"fuchsia\", target_os = \"vita\", target_os = \"wasi\")))]\n// WASI doesn't have [gs]etpriority.\nmod priority;\n#[cfg(target_os = \"wasi\")]\nmod priority {\n    /// `nice(inc)`—Adjust the scheduling priority of the current thread.\n    #[inline]\n    pub fn nice(inc: i32) -> crate::io::Result<i32> {\n        crate::backend::process::syscalls::nice(inc)\n    }\n}",
    ),
    once(
        &["process", "mod.rs"],
        "#[cfg(not(any(target_os = \"fuchsia\", target_os = \"vita\", target_os = \"wasi\")))]\npub use priority::*;",
        "#[cfg(not(any(target_os = \"fuchsia\", target_os = \"vita\")))]\npub use priority::*;",
    ),
    once(
        &["backend", "libc", "process", "syscalls.rs"],
        "#[cfg(not(any(target_os = \"fuchsia\", target_os = \"vita\", target_os = \"wasi\")))]\n#[inline]\npub(crate) fn nice(inc: i32) -> io::Result<i32> {\n    libc_errno::set_errno(libc_errno::Errno(0));\n    let r = unsafe { c::nice(inc) };",
        "#[cfg(not(any(target_os = \"fuchsia\", target_os = \"vita\")))]\n#[inline]\npub(crate) fn nice(inc: i32) -> io::Result<i32> {\n    #[cfg(target_os = \"wasi\")]\n    unsafe extern \"C\" {\n        fn nice(inc: c::c_int) -> c::c_int;\n    }\n    #[cfg(not(target_os = \"wasi\"))]\n    use c::nice;\n    libc_errno::set_errno(libc_errno::Errno(0));\n    let r = unsafe { nice(inc) };",
    ),
];

/// ring's system source of randomness, which it reads through getrandom on WASI for 32-bit memory
/// alone, and the island's getrandom serves for 64-bit memory too.
const RING: [Replacement; 1] = [once(
    &["rand.rs"],
    "    all(\n        target_arch = \"wasm32\",\n        any(\n            target_os = \"wasi\",",
    "    target_os = \"wasi\",\n    all(\n        target_arch = \"wasm32\",\n        any(\n            target_os = \"wasi\",",
)];

/// rustls-platform-verifier's verifier of unix, which trusts the system's certificates.
const VERIFIER: [Replacement; 2] = [
    Replacement {
        file: &["verification", "mod.rs"],
        from: "    any(unix, target_arch = \"wasm32\"),\n",
        to: "    any(unix, target_os = \"wasi\", target_arch = \"wasm32\"),\n",
        times: 2,
    },
    once(
        &["verification", "others.rs"],
        "        #[cfg(all(\n            unix,\n            not(target_os = \"android\"),",
        "        #[cfg(all(\n            any(unix, target_os = \"wasi\"),\n            not(target_os = \"android\"),",
    ),
];

/// rustls-native-certs's certificates of unix, and the files it has read, known by their device
/// and inode.
const NATIVE_CERTS: [Replacement; 4] = [
    once(
        &["lib.rs"],
        "#[cfg(all(unix, not(target_os = \"macos\")))]\nmod unix;\n#[cfg(all(unix, not(target_os = \"macos\")))]\nuse unix as platform;",
        "#[cfg(any(target_os = \"wasi\", all(unix, not(target_os = \"macos\"))))]\nmod unix;\n#[cfg(any(target_os = \"wasi\", all(unix, not(target_os = \"macos\"))))]\nuse unix as platform;",
    ),
    once(
        &["lib.rs"],
        "    #[cfg(unix)]\n    ids: std::collections::HashSet<(u64, u64)>,",
        "    #[cfg(any(unix, target_os = \"wasi\"))]\n    ids: std::collections::HashSet<(u64, u64)>,",
    ),
    once(
        &["lib.rs"],
        "        #[cfg(unix)]\n        {\n            use std::os::unix::fs::MetadataExt;",
        "        #[cfg(any(unix, target_os = \"wasi\"))]\n        {\n            use std::os::unix::fs::MetadataExt;",
    ),
    once(
        &["lib.rs"],
        "        #[cfg(not(unix))]\n        {\n            let _ = metadata;",
        "        #[cfg(not(any(unix, target_os = \"wasi\")))]\n        {\n            let _ = metadata;",
    ),
];

/// openssl-probe's directories and files of certificates, Linux's.
const OPENSSL_PROBE: [Replacement; 3] = [
    once(
        &["lib.rs"],
        "#[cfg(target_os = \"linux\")]\nconst CERTIFICATE_DIRS",
        "#[cfg(any(target_os = \"linux\", target_os = \"wasi\"))]\nconst CERTIFICATE_DIRS",
    ),
    once(
        &["lib.rs"],
        "#[cfg(target_os = \"linux\")]\nconst CERTIFICATE_FILE_NAMES",
        "#[cfg(any(target_os = \"linux\", target_os = \"wasi\"))]\nconst CERTIFICATE_FILE_NAMES",
    ),
    Replacement {
        file: &["lib.rs"],
        from: "#[cfg(not(any(\n    target_os = \"linux\",\n",
        to: "#[cfg(not(any(\n    target_os = \"linux\",\n    target_os = \"wasi\",\n",
        times: 2,
    },
];

/// Each crate an island patches, as cargo names it, with its replacements.
const PATCHES: [(&str, &[Replacement]); 9] = [
    ("mio", &MIO),
    ("tokio", &TOKIO),
    ("dirs_sys", &DIRS_SYS),
    ("wasmtime", &WASMTIME),
    ("rustix", &RUSTIX),
    ("ring", &RING),
    ("rustls_platform_verifier", &VERIFIER),
    ("rustls_native_certs", &NATIVE_CERTS),
    ("openssl_probe", &OPENSSL_PROBE),
];

/// The replacements of the crate cargo names `name`, which an island compiles for a widened WASI
/// target.
fn replacements(name: &str) -> &'static [Replacement] {
    PATCHES
        .iter()
        .find(|(patched, _)| *patched == name)
        .map_or(&[], |(_, replacements)| replacements)
}

/// Hashes every patch, so an island compiled with others is compiled again: cargo sees no file
/// or flag of a crate change when its patch does.
pub(super) fn hash_patches(hasher: &mut impl Hasher) {
    PATCHES.hash(hasher);
    (WASMTIME_PLATFORM, WASMTIME_FLAGS).hash(hasher);
}

/// What a crate is compiled with in place of its files: each file's replacements, the flags it is
/// compiled with and what is written at the end of its root.
pub(super) struct Patched {
    pub root: PathBuf,
    pub files: Vec<(PathBuf, Vec<(&'static str, &'static str, usize)>)>,
    pub flags: Vec<String>,
    pub injections: Vec<Injection>,
}

/// The patches of the crate these rustc arguments compile, where they compile it for a widened
/// WASI target; nothing for any other crate or target.
pub(super) fn patched(args: &[String]) -> Result<Option<Patched>, String> {
    let name = value_of(args, "--crate-name").unwrap_or_default();
    let replacements = replacements(name);
    if replacements.is_empty() || !widened_wasi(args)? {
        return Ok(None);
    }
    let root = crate_root(args, name)?;
    let directory = root.parent().unwrap_or(Path::new("."));
    let mut files: Vec<(PathBuf, Vec<(&'static str, &'static str, usize)>)> = Vec::new();
    for replacement in replacements {
        let file = replacement
            .file
            .iter()
            .fold(directory.to_path_buf(), |path, part| path.join(part));
        let edit = (replacement.from, replacement.to, replacement.times);
        match files.iter_mut().find(|(path, _)| *path == file) {
            Some((_, edits)) => edits.push(edit),
            None => files.push((file, vec![edit])),
        }
    }
    let (flags, injections) = if name == "wasmtime" {
        let injection = Injection {
            file: root.clone(),
            position: Position::End,
            source: WASMTIME_PLATFORM.to_owned(),
        };
        (WASMTIME_FLAGS.map(str::to_owned).to_vec(), vec![injection])
    } else {
        (Vec::new(), Vec::new())
    };
    Ok(Some(Patched {
        root,
        files,
        flags,
        injections,
    }))
}

/// `text`, the file `file` of the package `package`, by its name and version, with `edits` made
/// in it: each text replaced is in it as often as the edit says.
pub(super) fn replaced(
    mut text: String,
    package: &str,
    file: &Path,
    edits: &[(&'static str, &'static str, usize)],
) -> Result<String, String> {
    for (from, to, times) in edits {
        let found = text.matches(from).count();
        if found != *times {
            return Err(format!(
                "rydshift: {package}'s {} holds {found} of a text the island replaces, not {times}: the island knows another version of the crate",
                file.display()
            ));
        }
        text = text.replace(from, to);
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{
        DIRS_SYS, MIO, NATIVE_CERTS, OPENSSL_PROBE, RING, RUSTIX, TOKIO, VERIFIER, WASMTIME,
        replaced, replacements,
    };

    #[test]
    fn each_patched_crate_names_its_replacements() {
        assert_eq!(replacements("mio").len(), MIO.len());
        assert_eq!(replacements("tokio").len(), TOKIO.len());
        assert_eq!(replacements("dirs_sys").len(), DIRS_SYS.len());
        assert_eq!(replacements("wasmtime").len(), WASMTIME.len());
        assert_eq!(replacements("rustix").len(), RUSTIX.len());
        assert_eq!(replacements("ring").len(), RING.len());
        assert_eq!(
            replacements("rustls_platform_verifier").len(),
            VERIFIER.len()
        );
        assert_eq!(
            replacements("rustls_native_certs").len(),
            NATIVE_CERTS.len()
        );
        assert_eq!(replacements("openssl_probe").len(), OPENSSL_PROBE.len());
        assert!(replacements("serde").is_empty());
    }

    #[test]
    fn a_text_is_replaced_as_often_as_the_edit_says() {
        let file = Path::new("lib.rs");
        assert_eq!(
            replaced("a b a".to_owned(), "mio 1.0.0", file, &[("a", "c", 2)]),
            Ok("c b c".to_owned())
        );
        let refused = replaced("a b a".to_owned(), "mio 1.0.0", file, &[("a", "c", 1)]);
        assert!(refused.is_err_and(|error| error.contains("mio 1.0.0's lib.rs holds 2 of a text")));
        assert!(replaced("a b".to_owned(), "mio 1.0.0", file, &[("d", "c", 1)]).is_err());
    }
}
