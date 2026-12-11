//! What an island's standard library takes of WASI's second version: its sockets, which are its C
//! library's, as a program analysed for a unix host has them. Everything else it reaches through
//! the first version's calls, which its host answers, since the second version's bindings are of
//! 32-bit memory alone. Its home directory is the program's: `HOME`, or else the account's.

use std::path::Path;

use super::host_errors::{read, replaced, under, write};

/// An edit's file, under the standard library's source, the text it replaces, which the file holds
/// once, and what it becomes.
type Edit = (&'static [&'static str], &'static str, &'static str);

/// What changes where, under the standard library's source.
pub(super) const EDITS: [Edit; 12] = [
    (
        &["std", "Cargo.toml"],
        "[target.'cfg(all(target_os = \"wasi\", target_env = \"p1\"))'.dependencies]\nwasip1 = {",
        "[target.'cfg(all(target_os = \"wasi\", any(target_env = \"p1\", target_env = \"p2\")))'.dependencies]\nwasip1 = {",
    ),
    // The second version's bindings stay in the lock the library is compiled offline with.
    (
        &["std", "Cargo.toml"],
        "[target.'cfg(all(target_os = \"wasi\", target_env = \"p2\"))'.dependencies]\nwasip2 = {",
        "[target.'cfg(all(target_os = \"wasi\", target_env = \"p2\", target_env = \"p1\"))'.dependencies]\nwasip2 = {",
    ),
    (
        &["std", "src", "sys", "args", "mod.rs"],
        "    all(target_os = \"wasi\", target_env = \"p1\") => {\n        mod wasip1;\n        pub use wasip1::*;\n    }\n    all(target_os = \"wasi\", any(target_env = \"p2\", target_env = \"p3\")) => {",
        "    all(target_os = \"wasi\", any(target_env = \"p1\", target_env = \"p2\")) => {\n        mod wasip1;\n        pub use wasip1::*;\n    }\n    all(target_os = \"wasi\", target_env = \"p3\") => {",
    ),
    (
        &["std", "src", "sys", "random", "mod.rs"],
        "    all(target_os = \"wasi\", target_env = \"p1\") => {\n        mod wasip1;\n        pub use wasip1::fill_bytes;\n    }\n    all(target_os = \"wasi\", any(target_env = \"p2\", target_env = \"p3\")) => {",
        "    all(target_os = \"wasi\", any(target_env = \"p1\", target_env = \"p2\")) => {\n        mod wasip1;\n        pub use wasip1::fill_bytes;\n    }\n    all(target_os = \"wasi\", target_env = \"p3\") => {",
    ),
    (
        &["std", "src", "sys", "random", "mod.rs"],
        "    all(target_os = \"wasi\", not(target_env = \"p1\")),\n",
        "    all(target_os = \"wasi\", target_env = \"p3\"),\n",
    ),
    (
        &["std", "src", "sys", "pal", "wasi", "mod.rs"],
        "#[cfg(not(target_env = \"p1\"))]\nmod cabi_realloc;",
        "#[cfg(target_env = \"p3\")]\nmod cabi_realloc;",
    ),
    (
        &["std", "src", "sys", "pal", "wasi", "mod.rs"],
        "#[inline]\n#[cfg(target_env = \"p1\")]\npub(crate) fn err2io",
        "#[inline]\n#[cfg(any(target_env = \"p1\", target_env = \"p2\"))]\npub(crate) fn err2io",
    ),
    (
        &["std", "src", "os", "mod.rs"],
        "        #[cfg(target_env = \"p2\")]\n        pub mod wasip2;\n",
        "",
    ),
    (
        &["std", "src", "os", "wasi", "mod.rs"],
        "#![cfg_attr(not(target_env = \"p2\"), stable(feature = \"rust1\", since = \"1.0.0\"))]\n#![cfg_attr(target_env = \"p2\", unstable(feature = \"wasip2\", issue = \"none\"))]",
        "#![stable(feature = \"rust1\", since = \"1.0.0\")]",
    ),
    (
        &["std", "src", "sys", "thread_local", "key", "unix.rs"],
        "#[cfg(all(target_os = \"wasi\", target_env = \"p1\", target_feature = \"atomics\"))]",
        "#[cfg(all(target_os = \"wasi\", any(target_env = \"p1\", target_env = \"p2\"), target_feature = \"atomics\"))]",
    ),
    (
        &["std", "src", "os", "unix", "io", "mod.rs"],
        "        all(target_os = \"wasi\", target_env = \"p1\") => {\n            cvt(unsafe { libc::__wasilibc_fd_renumber",
        "        all(target_os = \"wasi\", any(target_env = \"p1\", target_env = \"p2\")) => {\n            cvt(unsafe { libc::__wasilibc_fd_renumber",
    ),
    (
        &["std", "src", "sys", "paths", "mod.rs"],
        "                JoinPathsError, SplitPaths, SplitPathsRef, current_exe, home_dir, join_paths,\n                split_paths, split_paths_ref,\n            };\n            pub use super::wasi::{chdir, getcwd, temp_dir};",
        "                JoinPathsError, SplitPaths, SplitPathsRef, current_exe, join_paths,\n                split_paths, split_paths_ref,\n            };\n            pub use super::wasi::{chdir, getcwd, home_dir, temp_dir};",
    ),
];

/// The home directory of an island, which unix's standard library reads: `HOME` where it is set
/// and not empty, and otherwise the account's, which the host looks up.
pub(super) const HOME: &str = r#"
pub fn home_dir() -> Option<PathBuf> {
    crate::env::var_os("HOME").filter(|home| !home.is_empty()).or_else(account_home).map(PathBuf::from)
}

fn account_home() -> Option<OsString> {
    #[link(wasm_import_module = "rydshift")]
    unsafe extern "C" {
        #[link_name = "home_directory"]
        fn home_directory(into: *mut u8, capacity: usize) -> isize;
    }
    let mut home = Vec::<u8>::with_capacity(256);
    let mut length = unsafe { home_directory(home.as_mut_ptr(), home.capacity()) };
    let wanted = usize::try_from(length).ok()?;
    if wanted > home.capacity() {
        home.reserve_exact(wanted);
        length = unsafe { home_directory(home.as_mut_ptr(), home.capacity()) };
    }
    let written = usize::try_from(length).ok()?.min(home.capacity());
    unsafe { home.set_len(written) };
    Some(OsString::from_vec(home))
}
"#;

/// Makes the island's standard library under `library` take WASI's second version's sockets and
/// the program's home directory.
pub(super) fn second(library: &Path) -> Result<(), String> {
    for (parts, from, to) in EDITS {
        let file = under(library, parts);
        write(&file, &replaced(&read(&file)?, (from, to))?)?;
    }
    let file = under(library, &["std", "src", "sys", "paths", "wasi.rs"]);
    let mut source = read(&file)?;
    source.push_str(HOME);
    write(&file, &source)
}
