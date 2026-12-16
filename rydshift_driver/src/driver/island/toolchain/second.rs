//! What an island's standard library takes of WASI's second version: its sockets, which are its C
//! library's, as a program analysed for a unix host has them. Everything else it reaches through
//! the first version's calls, which its host answers, since the second version's bindings are of
//! 32-bit memory alone. Its paths are unix's: its temporary directory is `TMPDIR` or else `/tmp`, its
//! home directory the program's, `HOME` or else the account's, its own file the program's, and a
//! list of paths is split and joined at `:`.

use std::path::Path;

use super::host_errors::{read, replaced, under, write};

/// An edit's file, under the standard library's source, the text it replaces, which the file holds
/// once, and what it becomes.
type Edit = (&'static [&'static str], &'static str, &'static str);

/// What changes where, under the standard library's source.
pub(super) const EDITS: [Edit; 13] = [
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
        "        mod wasi;\n        #[expect(dead_code)]\n        mod unsupported;\n        mod imp {\n            pub use super::unsupported::{\n                JoinPathsError, SplitPaths, SplitPathsRef, current_exe, home_dir, join_paths,\n                split_paths, split_paths_ref,\n            };\n            pub use super::wasi::{chdir, getcwd, temp_dir};\n        }",
        "        mod wasi;\n        mod imp {\n            pub use super::wasi::{\n                JoinPathsError, SplitPaths, SplitPathsRef, chdir, current_exe, getcwd, home_dir,\n                join_paths, split_paths, split_paths_ref, temp_dir,\n            };\n        }",
    ),
    (
        &["std", "src", "sys", "paths", "wasi.rs"],
        "pub fn temp_dir() -> PathBuf {\n    panic!(\"not supported by WASI yet\")\n}\n",
        "",
    ),
];

/// The paths of an island as unix's standard library has them: its temporary directory, `TMPDIR`
/// where it is set and otherwise `/tmp`, as the program's own `temp_dir` gives; its home directory,
/// `HOME` where it is set and not empty and otherwise the account's, which the host looks up; the
/// program's own file, which the host gives; and lists of paths split and joined at unix's separator.
pub(super) const PATHS: &str = r#"
pub fn temp_dir() -> PathBuf {
    crate::env::var_os("TMPDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"))
}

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

pub fn current_exe() -> io::Result<PathBuf> {
    #[link(wasm_import_module = "rydshift")]
    unsafe extern "C" {
        #[link_name = "current_program"]
        fn current_program(into: *mut u8, capacity: usize, length: *mut usize) -> u16;
    }
    let mut program = Vec::<u8>::with_capacity(256);
    loop {
        let mut length = 0;
        let errno = unsafe { current_program(program.as_mut_ptr(), program.capacity(), &mut length) };
        if errno != 0 {
            return Err(io::Error::from_raw_os_error(crate::sys::io::target_code(i32::from(errno))));
        }
        if length <= program.capacity() {
            unsafe { program.set_len(length) };
            return Ok(PathBuf::from(OsString::from_vec(program)));
        }
        program.reserve_exact(length);
    }
}

const PATH_SEPARATOR: u8 = b':';

pub type SplitPaths<'a> = crate::iter::Map<
    crate::slice::Split<'a, u8, impl FnMut(&u8) -> bool + 'static>,
    impl FnMut(&[u8]) -> PathBuf + 'static,
>;

#[define_opaque(SplitPaths)]
pub fn split_paths(unparsed: &crate::ffi::OsStr) -> SplitPaths<'_> {
    fn is_separator(&b: &u8) -> bool {
        b == PATH_SEPARATOR
    }

    fn into_pathbuf(part: &[u8]) -> PathBuf {
        PathBuf::from(crate::ffi::OsStr::from_bytes(part))
    }

    unparsed.as_bytes().split(is_separator).map(into_pathbuf)
}

pub type SplitPathsRef<'a> = crate::iter::Map<
    crate::slice::Split<'a, u8, impl FnMut(&u8) -> bool + 'static>,
    impl FnMut(&[u8]) -> &'_ path::Path + 'static,
>;

pub fn split_paths_ref(unparsed: &crate::ffi::OsStr) -> Option<SplitPathsRef<'_>> {
    #[define_opaque(SplitPathsRef)]
    fn split_paths_ref(unparsed: &crate::ffi::OsStr) -> SplitPathsRef<'_> {
        fn is_separator(&b: &u8) -> bool {
            b == PATH_SEPARATOR
        }

        fn into_path(part: &[u8]) -> &path::Path {
            path::Path::new(crate::ffi::OsStr::from_bytes(part))
        }

        unparsed.as_bytes().split(is_separator).map(into_path)
    }

    Some(split_paths_ref(unparsed))
}

#[derive(Debug)]
pub struct JoinPathsError;

pub fn join_paths<I, T>(paths: I) -> Result<OsString, JoinPathsError>
where
    I: Iterator<Item = T>,
    T: AsRef<crate::ffi::OsStr>,
{
    let mut joined = Vec::new();

    for (i, path) in paths.enumerate() {
        let path = path.as_ref().as_bytes();
        if i > 0 {
            joined.push(PATH_SEPARATOR)
        }
        if path.contains(&PATH_SEPARATOR) {
            return Err(JoinPathsError);
        }
        joined.extend_from_slice(path);
    }
    Ok(OsStringExt::from_vec(joined))
}

impl crate::fmt::Display for JoinPathsError {
    fn fmt(&self, f: &mut crate::fmt::Formatter<'_>) -> crate::fmt::Result {
        write!(f, "path segment contains separator `{}`", char::from(PATH_SEPARATOR))
    }
}

impl crate::error::Error for JoinPathsError {}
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
    source.push_str(PATHS);
    write(&file, &source)
}
