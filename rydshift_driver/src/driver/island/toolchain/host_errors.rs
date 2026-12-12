//! The errors of the operating system in an island's standard library, which are the host's: the
//! program the island is part of reads an error's number, kind and text as its platform gives
//! them, and so does the island, which asks its host for each through the module `rydshift`. Its
//! `errno` holds WASI's number of a call that failed, which it gives as the host's.

use std::path::Path;

/// Where `ErrorKind` is declared, whose order the host numbers a kind by.
const KINDS: [&str; 4] = ["core", "src", "io", "error.rs"];

/// Where the functions that read an error of the operating system are, which the host's
/// functions are added to.
const ERRORS: [&str; 6] = ["std", "src", "sys", "io", "error", "unix.rs"];

/// Where a socket and the kinds of socket made of one are.
const SOCKET: [&str; 7] = [
    "std",
    "src",
    "sys",
    "net",
    "connection",
    "socket",
    "unix.rs",
];
const SOCKETS: [&str; 7] = ["std", "src", "sys", "net", "connection", "socket", "mod.rs"];

/// A text of a file under the standard library's source, which the file holds once, and what it
/// becomes.
type Replacement = (&'static str, &'static str);

/// An edit's file, under the standard library's source, the text it replaces, which the file holds
/// once, and what it becomes.
type Edit = (&'static [&'static str], &'static str, &'static str);

/// What changes where, under the standard library's source. A WASI number becomes the host's
/// where it enters an error, and what compares an error's number with one of WASI's names, or makes
/// an error of one, takes the host's number of that name.
const EDITS: [Edit; 15] = [
    (
        &ERRORS,
        "#[cfg(target_os = \"wasi\")]\npub fn errno() -> i32 {\n    unsafe { libc_errno as i32 }\n}",
        "#[cfg(target_os = \"wasi\")]\npub fn errno() -> i32 {\n    host_code(unsafe { libc_errno as i32 })\n}",
    ),
    (
        &ERRORS,
        "#[inline]\npub fn is_interrupted(errno: i32) -> bool {\n    errno == libc::EINTR\n}",
        "#[inline]\npub fn is_interrupted(errno: i32) -> bool {\n    matches!(decode_error_kind(errno), io::ErrorKind::Interrupted)\n}",
    ),
    (
        &["std", "src", "sys", "io", "mod.rs"],
        "pub use error::{decode_error_kind, errno, format_error, is_interrupted};",
        "pub use error::{decode_error_kind, errno, format_error, host_code, is_interrupted};",
    ),
    (
        &["std", "src", "sys", "pal", "wasi", "mod.rs"],
        "crate::io::Error::from_raw_os_error(err.raw().into())",
        "crate::io::Error::from_raw_os_error(crate::sys::io::host_code(err.raw().into()))",
    ),
    (
        &["std", "src", "sys", "thread", "unix.rs"],
        "Err(io::Error::from_raw_os_error(ret))",
        "Err(io::Error::from_raw_os_error(crate::sys::io::host_code(ret)))",
    ),
    (
        &["std", "src", "sys", "thread", "unix.rs"],
        "\"failed to join thread: {}\", io::Error::from_raw_os_error(ret)",
        "\"failed to join thread: {}\", io::Error::from_raw_os_error(crate::sys::io::host_code(ret))",
    ),
    (
        &["std", "src", "sys", "paths", "wasi.rs"],
        "error.raw_os_error() != Some(libc::ERANGE)",
        "error.raw_os_error() != Some(crate::sys::io::host_code(libc::ERANGE))",
    ),
    (
        &["std", "src", "sys", "stdio", "unix.rs"],
        "err.raw_os_error() == Some(EBADF as i32)",
        "err.raw_os_error() == Some(crate::sys::io::host_code(EBADF as i32))",
    ),
    (
        &["std", "src", "sys", "fs", "unix.rs"],
        "matches!(err.raw_os_error(), Some(libc::ENOENT))",
        "err.raw_os_error() == Some(crate::sys::io::host_code(libc::ENOENT))",
    ),
    (
        &["std", "src", "sys", "fs", "unix.rs"],
        "== -1 && errno() == libc::EBADF",
        "== -1 && errno() == crate::sys::io::host_code(libc::EBADF)",
    ),
    (
        &SOCKET,
        "libc::EINTR => continue,\n                    libc::EISCONN => return Ok(()),",
        "code if code == crate::sys::io::host_code(libc::EINTR) => continue,\n                    code if code == crate::sys::io::host_code(libc::EISCONN) => return Ok(()),",
    ),
    (
        &SOCKET,
        "e.raw_os_error() == Some(libc::EINPROGRESS)",
        "e.raw_os_error() == Some(crate::sys::io::host_code(libc::EINPROGRESS))",
    ),
    (
        &SOCKET,
        "Ok(Some(io::Error::from_raw_os_error(raw as i32)))",
        "Ok(Some(io::Error::from_raw_os_error(crate::sys::io::host_code(raw))))",
    ),
    (
        &SOCKETS,
        "from_raw_os_error(c::EMSGSIZE));\n        }\n        let (dst, dstlen)",
        "from_raw_os_error(crate::sys::io::host_code(c::EMSGSIZE)));\n        }\n        let (dst, dstlen)",
    ),
    (
        &SOCKETS,
        "from_raw_os_error(c::EMSGSIZE));\n        }\n        let ret",
        "from_raw_os_error(crate::sys::io::host_code(c::EMSGSIZE)));\n        }\n        let ret",
    ),
];

/// One more in the same file, whose old text the edit before it does not touch.
const NOT_A_DIRECTORY: Replacement = (
    "Err(err) if matches!(err.raw_os_error(), Some(libc::ENOTDIR | libc::ELOOP)) => {",
    "Err(err)\n                if [libc::ENOTDIR, libc::ELOOP]\n                    .map(crate::sys::io::host_code)\n                    .iter()\n                    .any(|code| err.raw_os_error() == Some(*code)) =>\n            {",
);

/// The start of `decode_error_kind`, and what it becomes.
const DECODE: Replacement = (
    "pub fn decode_error_kind(errno: i32) -> io::ErrorKind {\n",
    "pub fn decode_error_kind(errno: i32) -> io::ErrorKind {\n    rydshift_host::kind(errno)\n}\n",
);

/// The start of `format_error`, and what it becomes.
const FORMAT: Replacement = (
    "pub fn format_error(errno: i32, f: &mut fmt::Formatter<'_>) -> fmt::Result {\n",
    "pub fn format_error(errno: i32, f: &mut fmt::Formatter<'_>) -> fmt::Result {\n    rydshift_host::format(errno, f)\n}\n",
);

/// The functions the host gives, and what reads them, after which each kind is matched.
const HOST: &str = r#"
/// The host's number of WASI's error `wasi`: an island's errors are numbered as its host's.
pub fn host_code(wasi: i32) -> i32 {
    unsafe { rydshift_host::host_code(wasi) }
}

mod rydshift_host {
    use crate::fmt::{self, Write};
    use crate::io;

    #[link(wasm_import_module = "rydshift")]
    unsafe extern "C" {
        #[link_name = "os_code"]
        pub(super) fn host_code(wasi: i32) -> i32;
        #[link_name = "os_kind"]
        fn host_kind(code: i32) -> u32;
        #[link_name = "os_text"]
        fn host_text(code: i32, into: *mut u8, capacity: usize) -> usize;
    }

    pub(super) fn format(code: i32, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = crate::vec::Vec::<u8>::with_capacity(128);
        let mut length = unsafe { host_text(code, text.as_mut_ptr(), text.capacity()) };
        if length > text.capacity() {
            text.reserve_exact(length);
            length = unsafe { host_text(code, text.as_mut_ptr(), text.capacity()) };
        }
        unsafe { text.set_len(length.min(text.capacity())) };
        for chunk in text.utf8_chunks() {
            f.write_str(chunk.valid())?;
            if !chunk.invalid().is_empty() {
                f.write_char(char::REPLACEMENT_CHARACTER)?;
            }
        }
        Ok(())
    }

    pub(super) fn kind(code: i32) -> io::ErrorKind {
        match unsafe { host_kind(code) } {
"#;

/// Everything this changes, which the toolchain is kept by.
pub(super) const PATCHED: ([Edit; 15], [Replacement; 3], &str) =
    (EDITS, [NOT_A_DIRECTORY, DECODE, FORMAT], HOST);

pub(super) fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// Replaces `from` in `source`, which must hold it once.
pub(super) fn replaced(source: &str, (from, to): (&str, &str)) -> Result<String, String> {
    match source.matches(from).count() {
        1 => Ok(source.replacen(from, to, 1)),
        count => Err(format!(
            "rydshift: the island's standard library holds {count} of the text it is changed at, where it changes one: {from}"
        )),
    }
}

/// Replaces the function that starts with `start` in `source` with `to`: up to its first line
/// that closes it, as rustfmt writes one.
fn function_replaced(source: &str, (start, to): (&str, &str)) -> Result<String, String> {
    let [(at, _)] = source.match_indices(start).collect::<Vec<_>>()[..] else {
        return Err(format!(
            "rydshift: the island's standard library has no one function that starts {start}"
        ));
    };
    let Some(end) = source.get(at..).and_then(|rest| rest.find("\n}\n")) else {
        return Err(format!(
            "rydshift: the island's standard library has no end to the function that starts {start}"
        ));
    };
    let end = at.saturating_add(end).saturating_add(3);
    Ok(format!(
        "{}{to}{}",
        source.get(..at).unwrap_or_default(),
        source.get(end..).unwrap_or_default()
    ))
}

/// The kinds `ErrorKind` declares in `source`, in its order.
fn kinds(source: &str) -> Result<Vec<&str>, String> {
    let declaration = source
        .split_once("pub enum ErrorKind {")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(body, _)| body)
        .ok_or("rydshift: the standard library declares no `ErrorKind`")?;
    Ok(declaration
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_suffix(','))
        .filter(|name| {
            name.chars().next().is_some_and(char::is_uppercase)
                && name.chars().all(char::is_alphanumeric)
        })
        .collect())
}

/// The file at `parts` under `library`.
pub(super) fn under(library: &Path, parts: &[&str]) -> std::path::PathBuf {
    parts
        .iter()
        .fold(library.to_path_buf(), |path, part| path.join(part))
}

pub(super) fn write(path: &Path, source: &str) -> Result<(), String> {
    std::fs::write(path, source)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Makes the island's standard library under `library` read the errors of the operating system
/// as the host's.
pub(super) fn hosted(library: &Path) -> Result<(), String> {
    for (parts, from, to) in EDITS {
        let file = under(library, parts);
        write(&file, &replaced(&read(&file)?, (from, to))?)?;
    }
    let file = under(library, &["std", "src", "sys", "fs", "unix.rs"]);
    write(&file, &replaced(&read(&file)?, NOT_A_DIRECTORY)?)?;
    let file = under(library, &ERRORS);
    let mut source = function_replaced(&read(&file)?, DECODE)?;
    source = function_replaced(&source, FORMAT)?;
    source.push_str(HOST);
    for (index, kind) in kinds(&read(&under(library, &KINDS))?)?.iter().enumerate() {
        source.push_str(&format!("            {index} => io::ErrorKind::{kind},\n"));
    }
    source.push_str("            _ => io::ErrorKind::Uncategorized,\n        }\n    }\n}\n");
    write(&file, &source)
}

#[cfg(test)]
mod tests {
    use super::{function_replaced, kinds, replaced};

    #[test]
    fn a_function_is_replaced_up_to_the_line_that_closes_it() {
        let source = "fn before() {}\npub fn decode(code: i32) -> u8 {\n    match code {\n        _ => 0,\n    }\n}\nfn after() {}\n";
        assert_eq!(
            function_replaced(source, ("pub fn decode(code: i32) -> u8 {\n", "NEW\n")),
            Ok("fn before() {}\nNEW\nfn after() {}\n".to_owned())
        );
        assert!(function_replaced(source, ("pub fn absent() {\n", "")).is_err());
    }

    #[test]
    fn what_is_replaced_is_there_once() {
        assert_eq!(replaced("a b a", ("b", "c")), Ok("a c a".to_owned()));
        assert!(replaced("a b a", ("a", "c")).is_err());
        assert!(replaced("a b a", ("d", "c")).is_err());
    }

    #[test]
    fn the_kinds_are_read_in_the_order_they_are_declared() {
        let source = "/// Kinds.\n#[non_exhaustive]\npub enum ErrorKind {\n    /// An entity was not found, often a file.\n    #[stable(since = \"1.0.0\")]\n    NotFound,\n    /// Then,\n    PermissionDenied,\n}\n";
        assert_eq!(kinds(source), Ok(vec!["NotFound", "PermissionDenied"]));
    }
}
