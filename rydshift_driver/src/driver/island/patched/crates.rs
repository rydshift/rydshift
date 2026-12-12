//! What each crate an island patches has replaced, as the crates are published.

/// A text of a file under a crate's root directory, how often the file holds it, and what it
/// becomes.
#[derive(Hash)]
pub(in crate::driver::island) struct Replacement {
    pub file: &'static [&'static str],
    pub from: &'static str,
    pub to: &'static str,
    pub times: usize,
}

pub(in crate::driver::island) const fn once(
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

/// An expression for the host's number of the WASI error number `$code`, as an `io::Error` holds
/// it; and one for WASI's number of the host's error `$code`, 0 where WASI has none.
macro_rules! host_code {
    ($code:literal) => {
        concat!(
            "{ #[link(wasm_import_module = \"rydshift\")] unsafe extern \"C\" { #[link_name = \"os_code\"] fn host_code(wasi: i32) -> i32; } unsafe { host_code(",
            $code,
            ") } }"
        )
    };
}
macro_rules! wasi_code {
    ($code:literal) => {
        concat!(
            "{ #[link(wasm_import_module = \"rydshift\")] unsafe extern \"C\" { #[link_name = \"os_errno\"] fn wasi_code(host: i32) -> i32; } unsafe { wasi_code(",
            $code,
            ") } }"
        )
    };
}

/// The comparison of an error's number with that of a connection still being made, which the host
/// numbers, and what it becomes.
const IN_PROGRESS: (&str, &str) = (
    "raw_os_error() == Some(libc::EINPROGRESS)",
    concat!(
        "raw_os_error() == Some(",
        host_code!("libc::EINPROGRESS"),
        ")"
    ),
);
const NOT_IN_PROGRESS: (&str, &str) = (
    "raw_os_error() != Some(libc::EINPROGRESS)",
    concat!(
        "raw_os_error() != Some(",
        host_code!("libc::EINPROGRESS"),
        ")"
    ),
);

/// Mio's waker, which another thread wakes a poll through, and the pipe it is made of; and the
/// errors it compares with the host's.
pub(super) const MIO: [Replacement; 13] = [
    once(
        &["sys", "unix", "tcp.rs"],
        NOT_IN_PROGRESS.0,
        NOT_IN_PROGRESS.1,
    ),
    once(
        &["sys", "unix", "uds", "stream.rs"],
        IN_PROGRESS.0,
        IN_PROGRESS.1,
    ),
    once(
        &["sys", "unix", "selector", "poll.rs"],
        "raw_os_error() == Some(libc::EAGAIN)",
        concat!("raw_os_error() == Some(", host_code!("libc::EAGAIN"), ")"),
    ),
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
/// options of what it keeps in; and the errors it compares with the host's.
pub(super) const TOKIO: [Replacement; 9] = [
    once(
        &["net", "tcp", "socket.rs"],
        NOT_IN_PROGRESS.0,
        NOT_IN_PROGRESS.1,
    ),
    once(
        &["net", "unix", "socket.rs"],
        NOT_IN_PROGRESS.0,
        NOT_IN_PROGRESS.1,
    ),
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

/// The error socket2 compares with the host's, and the one it makes of a socket's.
pub(super) const SOCKET2: [Replacement; 2] = [
    once(&["socket.rs"], IN_PROGRESS.0, IN_PROGRESS.1),
    once(
        &["socket.rs"],
        "io::Error::from_raw_os_error(errno)",
        concat!("io::Error::from_raw_os_error(", host_code!("errno"), ")"),
    ),
];

/// The `io::Error` made of a number of errno's.
pub(super) const ERRNO: [Replacement; 1] = [once(
    &["lib.rs"],
    "io::Error::from_raw_os_error(errno.0)",
    concat!("io::Error::from_raw_os_error(", host_code!("errno.0"), ")"),
)];

/// dirs-sys's home directory, which is the standard library's, and the user's directories, read
/// as unix reads them.
pub(super) const DIRS_SYS: [Replacement; 4] = [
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
pub(super) const WASMTIME: [Replacement; 1] = [once(
    &["config.rs"],
    "            if !cfg!(has_virtual_memory) {\n                tunables.memory_reservation = 0;",
    "            if !cfg!(has_virtual_memory) || cfg!(target_os = \"wasi\") {\n                tunables.memory_reservation = 0;",
)];

/// Wasmtime's platform, which it asks its embedder for on a system it has no layer of its own for,
/// written at the end of its root; and the virtual memory that platform gives, which its pooling
/// allocator, its shared memories and its stacks of stack switching map their memory with.
pub(super) const WASMTIME_PLATFORM: &str = include_str!("../wasmtime_platform.rs.txt");
pub(super) const WASMTIME_FLAGS: [&str; 2] = ["--cfg", "has_virtual_memory"];

/// rustix's `nice`, which the island's C library has and WASI's has not, and its `Errno` made an
/// `io::Error` and read from one.
pub(super) const RUSTIX: [Replacement; 5] = [
    once(
        &["io", "errno.rs"],
        "Self::from_raw_os_error(err.raw_os_error() as _)",
        concat!(
            "Self::from_raw_os_error(",
            host_code!("err.raw_os_error()"),
            ")"
        ),
    ),
    once(
        &["backend", "libc", "io", "errno.rs"],
        ".and_then(|raw| if raw != 0 { Some(Self(raw)) } else { None })",
        concat!(
            ".map(|raw| ",
            wasi_code!("raw"),
            ").and_then(|raw| if raw != 0 { Some(Self(raw)) } else { None })"
        ),
    ),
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
pub(super) const RING: [Replacement; 1] = [once(
    &["rand.rs"],
    "    all(\n        target_arch = \"wasm32\",\n        any(\n            target_os = \"wasi\",",
    "    target_os = \"wasi\",\n    all(\n        target_arch = \"wasm32\",\n        any(\n            target_os = \"wasi\",",
)];

/// rustls-platform-verifier's verifier of unix, which trusts the system's certificates.
pub(super) const VERIFIER: [Replacement; 2] = [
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
pub(super) const NATIVE_CERTS: [Replacement; 4] = [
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
pub(super) const OPENSSL_PROBE: [Replacement; 3] = [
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
pub(super) const PATCHES: [(&str, &[Replacement]); 11] = [
    ("mio", &MIO),
    ("tokio", &TOKIO),
    ("socket2", &SOCKET2),
    ("errno", &ERRNO),
    ("dirs_sys", &DIRS_SYS),
    ("wasmtime", &WASMTIME),
    ("rustix", &RUSTIX),
    ("ring", &RING),
    ("rustls_platform_verifier", &VERIFIER),
    ("rustls_native_certs", &NATIVE_CERTS),
    ("openssl_probe", &OPENSSL_PROBE),
];
