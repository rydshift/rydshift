//! Crates whose WASI code assumes less of the system than an island's host gives, compiled for a
//! widened WASI target as they are for unix: mio wakes a thread waiting on its poll through a
//! pipe, as unix's `poll(2)` selector does, and tokio's I/O driver is woken through it; tokio's
//! networking, files and threads are those of the second version of WASI, whose sockets the island
//! has, and its TCP stream has a descriptor; dirs-sys finds the home directory and the user's
//! directories as on unix; wasmtime is given the platform it asks an embedder for; rustix has
//! `nice`; ring reads its randomness through getrandom; and rustls-platform-verifier trusts the
//! system's certificates, which rustls-native-certs reads where openssl-probe finds them on Linux
//! (their manifests are `copies.rs`'s); and the `libc` crate numbers its names as the island's C
//! library does, which is as the program's target does. Each text replaced is held to be in its
//! file as often as it says, so a version written otherwise is refused rather than compiled as it
//! is.

mod crates;

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{Injection, Position};
use rydshift_ir::island::numbering::LibcName;

use super::random::{crate_root, widened_wasi};
use super::session::value_of;
use super::toolchain::read_numbering;

use crates::{PATCHES, WASMTIME_FLAGS, WASMTIME_PLATFORM};
pub(super) use crates::{Replacement, once};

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

/// A text of a file, what it is replaced by, and how often the file holds it.
pub(super) type Edit = (&'static str, &'static str, usize);

/// What a crate is compiled with in place of its files: each file's replacements, the flags it is
/// compiled with and what is written at the end of its root.
pub(super) struct Patched {
    pub root: PathBuf,
    pub files: Vec<(PathBuf, Vec<Edit>)>,
    pub flags: Vec<String>,
    pub injections: Vec<Injection>,
    pub numbered: Option<Numbered>,
}

/// The files of the `libc` crate whose names take the island's values, and the values.
pub(super) struct Numbered {
    pub files: Vec<PathBuf>,
    pub values: Vec<(LibcName, i64)>,
}

/// Where the `libc` crate defines the names for WASI, under its root module's directory.
const NUMBERED: [&[&str]; 2] = [&["wasi", "mod.rs"], &["wasi", "p2.rs"]];

/// The patches of the crate these rustc arguments compile, where they compile it for a widened
/// WASI target; nothing for any other crate or target.
pub(super) fn patched(args: &[String]) -> Result<Option<Patched>, String> {
    let name = value_of(args, "--crate-name").unwrap_or_default();
    let replacements = replacements(name);
    if (replacements.is_empty() && name != "libc") || !widened_wasi(args)? {
        return Ok(None);
    }
    let root = crate_root(args, name)?;
    let directory = root.parent().unwrap_or(Path::new("."));
    let numbered = if name == "libc" {
        let target = value_of(args, "--target").unwrap_or_default();
        let files = NUMBERED
            .iter()
            .map(|parts| {
                parts
                    .iter()
                    .fold(directory.to_path_buf(), |path, part| path.join(part))
            })
            // A file of a version that lacks it is no file the session reads.
            .map(|file| std::fs::canonicalize(&file).unwrap_or(file))
            .collect();
        Some(Numbered {
            files,
            values: read_numbering(Path::new(target))?,
        })
    } else {
        None
    };
    let mut files: Vec<(PathBuf, Vec<Edit>)> = Vec::new();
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
        numbered,
    }))
}

/// `text`, the file `file` of the package `package`, by its name and version, with `edits` made
/// in it: each text replaced is in it as often as the edit says.
pub(super) fn replaced(
    mut text: String,
    package: &str,
    file: &Path,
    edits: &[Edit],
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

    use super::crates::{
        DIRS_SYS, MIO, NATIVE_CERTS, OPENSSL_PROBE, RING, RUSTIX, TOKIO, VERIFIER, WASMTIME,
    };
    use super::{replaced, replacements};

    #[test]
    fn each_patched_crate_names_its_replacements() {
        assert_eq!(replacements("mio").len(), MIO.len());
        assert_eq!(replacements("tokio").len(), TOKIO.len());
        assert!(replacements("socket2").is_empty());
        assert!(replacements("errno").is_empty());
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
