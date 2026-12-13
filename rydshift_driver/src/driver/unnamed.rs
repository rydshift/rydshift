//! Paths of `rydshift.toml` that name nothing in a crate. A package's library and a binary of it
//! may have one name, as cargo lays a package out, and a path that begins with it is of either: each
//! session says what its own crate does not have, and the build refuses what none of them has.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::unit_name;

use super::metadata::Package;

/// The crate names a library and a binary of one package share, for the wrapper, with a space
/// between each.
pub(super) const NAMESAKES_ENV: &str = "RYDSHIFT_NAMESAKES";

/// What a session does with a path that names nothing in its crate.
pub(super) enum Unnamed {
    /// No other crate has the name, and the path is an error.
    Refused,
    /// Another crate of the package has the name, and what names nothing here is kept at this path
    /// for the build.
    Kept(PathBuf),
    /// A binary of the package of this dependency has the name, and the build does not analyse it.
    Noted,
}

/// Whether a library and a binary of one package are both named `crate_name`.
pub(super) fn is_shared(crate_name: &str) -> bool {
    std::env::var(NAMESAKES_ENV)
        .is_ok_and(|shared| shared.split(' ').any(|shared| shared == crate_name))
}

/// Where in `package`, the directory of a package's files, its crate kept as `name` says which
/// paths name nothing in it.
pub(super) fn kept_at(package: &Path, name: &str) -> PathBuf {
    package.join("unnamed").join(format!("{name}.json"))
}

/// `message`, where a binary the build does not analyse may have what it says the library lacks.
pub(super) fn noted(message: &str) -> String {
    format!("{message}; a binary of its package has the same name, and may have it")
}

/// Keeps `messages`, why each path names nothing in a crate, at `path`.
pub(super) fn keep(path: &Path, messages: &[String]) -> Result<(), String> {
    let text = serde_json::to_string(messages)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    path.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, text))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Reports each path that names nothing in any crate of its name of `package`, whose files are in
/// `directory`: whether there were any. Where one of the crates was not analysed, as a package to
/// publish has no binary, what the others lack is only noted.
pub(super) fn report(package: &Package, directory: &Path) -> Result<bool, String> {
    let mut any = false;
    for name in package.namesakes() {
        let mut lacking: Option<BTreeSet<String>> = None;
        let mut every = true;
        for unit in package.units_named(&name) {
            let path = kept_at(directory, &unit_name(unit, &name));
            let messages: BTreeSet<String> = match std::fs::read_to_string(&path) {
                Ok(text) => serde_json::from_str(&text)
                    .map_err(|error| format!("invalid {}: {error}", path.display()))?,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    every = false;
                    continue;
                }
                Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
            };
            lacking = Some(match lacking {
                Some(lacking) => lacking.intersection(&messages).cloned().collect(),
                None => messages,
            });
        }
        for message in lacking.into_iter().flatten() {
            if every {
                eprintln!("error: {message}\n");
                any = true;
            } else {
                eprintln!("note: {}\n", noted(&message));
            }
        }
    }
    Ok(any)
}
