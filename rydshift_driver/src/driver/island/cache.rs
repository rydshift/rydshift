//! What an island's target directory keeps between builds. Cargo sees neither what is written
//! into a crate nor the island's settings, so the directory is emptied when the settings change,
//! and a crate whose manifests changed is removed from it, to be compiled again, as are the
//! package's where the driver that compiles them changed; every other crate stays compiled, and
//! an island of a build that stopped after it stays built.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use rydshift_ir::island::manifest::Manifest;

use super::copies::hash_copies;
use super::patched::hash_patches;
use super::written::kept_written;
use super::{DEPENDENCIES, HOSTED};

/// The settings an island's target directory was compiled with.
pub(super) fn island_cache_stamp(manifest: &Manifest, rust_flags: &[String]) -> String {
    let mut hasher = DefaultHasher::new();
    std::mem::discriminant(&manifest.panics).hash(&mut hasher);
    manifest.atomic_width.hash(&mut hasher);
    std::mem::discriminant(&manifest.table_group).hash(&mut hasher);
    manifest.overflow_checks.hash(&mut hasher);
    manifest.debug_assertions.hash(&mut hasher);
    rust_flags.hash(&mut hasher);
    hash_patches(&mut hasher);
    hash_copies(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Readies `kept`, the island's target directory, for a build with the settings `stamp` of the
/// crates whose manifests are under `manifests`: emptied where its settings were others, and
/// otherwise rid of each crate whose manifests are not those it was compiled with. `package`'s
/// crates, whose sessions are the driver `sessions` names, and the island `artifact_path` go where
/// the package's manifests or those sessions changed, or the island is not there.
pub(super) fn prepare_island_target_dir(
    kept: &Path,
    manifests: &Path,
    package: &str,
    artifact_path: &Path,
    stamp: &str,
    sessions: &str,
) -> Result<(), String> {
    let package = package.replace('-', "_");
    let sessions_file = kept.join("sessions.txt");
    let stamp_file = kept.join("island.stamp");
    let injected_file = kept.join("injected.txt");
    let current = injected_crates(manifests, &package)?;
    let stamp_matches = match std::fs::read_to_string(&stamp_file) {
        Ok(existing) => existing == stamp,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => return Err(format!("cannot read {}: {error}", stamp_file.display())),
    };
    if stamp_matches {
        let previous = match std::fs::read_to_string(&injected_file) {
            Ok(previous) => read_injected(&previous),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(format!("cannot read {}: {error}", injected_file.display())),
        };
        let mut purged = changed(&previous, &current);
        let same_sessions = match std::fs::read_to_string(&sessions_file) {
            Ok(existing) => existing == sessions,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => return Err(format!("cannot read {}: {error}", sessions_file.display())),
        };
        if !same_sessions || !artifact_path.exists() {
            purged.push(package.clone());
        }
        // The list goes before anything it vouches for: a build stopped here purges again.
        remove_file(&injected_file)?;
        if purged.contains(&package) {
            remove_file(artifact_path)?;
        }
        purge(&kept.join("debug"), &purged)?;
    } else {
        match std::fs::remove_dir_all(kept) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot remove {}: {error}", kept.display())),
        }
        std::fs::create_dir_all(kept)
            .map_err(|error| format!("cannot create {}: {error}", kept.display()))?;
        std::fs::write(&stamp_file, stamp)
            .map_err(|error| format!("cannot write {}: {error}", stamp_file.display()))?;
    }
    std::fs::write(&sessions_file, sessions)
        .map_err(|error| format!("cannot write {}: {error}", sessions_file.display()))?;
    std::fs::write(&injected_file, written_injected(&current))
        .map_err(|error| format!("cannot write {}: {error}", injected_file.display()))
}

/// Each crate something is written into, by its name, with a hash of its manifests: every crate
/// of `package`, which cargo compiles in one directory, by the package's.
fn injected_crates(manifests: &Path, package: &str) -> Result<BTreeMap<String, u64>, String> {
    let mut hashers: BTreeMap<String, DefaultHasher> = BTreeMap::new();
    for directory in [
        manifests.to_path_buf(),
        manifests.join(DEPENDENCIES),
        manifests.join(HOSTED),
    ] {
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("cannot read {}: {error}", directory.display())),
        };
        let mut files = Vec::new();
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
            files.push(entry.path());
        }
        files.sort();
        for file in files {
            let Some(crate_name) = file
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(".json"))
                .and_then(|stem| {
                    stem.strip_prefix("lib-")
                        .or_else(|| stem.strip_prefix("bin-"))
                })
            else {
                continue;
            };
            let bytes = std::fs::read(&file)
                .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
            let name = if directory == manifests {
                package.to_owned()
            } else {
                crate_name.replace('-', "_")
            };
            let hasher = hashers.entry(name).or_default();
            file.hash(hasher);
            bytes.hash(hasher);
            // What is written into the crate is made of its manifest by this driver, and is no
            // file cargo could look at.
            let written = file
                .file_name()
                .and_then(|name| name.to_str())
                .map_or(Ok(None), |name| kept_written(manifests, name))?;
            if let Some((_, _, injections, files)) = written {
                for injection in injections {
                    injection.source.hash(hasher);
                }
                for served in files {
                    served.source.hash(hasher);
                }
            }
        }
    }
    Ok(hashers
        .into_iter()
        .map(|(name, hasher)| (name, hasher.finish()))
        .collect())
}

/// The crates of `injected.txt`, a line `<crate> <hash>` each; a line without a hash is a crate
/// whose manifests are not known.
fn read_injected(text: &str) -> BTreeMap<String, Option<u64>> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| match line.split_once(' ') {
            Some((name, hash)) => (name.to_owned(), u64::from_str_radix(hash, 16).ok()),
            None => (line.to_owned(), None),
        })
        .collect()
}

fn written_injected(crates: &BTreeMap<String, u64>) -> String {
    crates
        .iter()
        .map(|(name, hash)| format!("{name} {hash:016x}\n"))
        .collect()
}

/// The crates whose manifests differ between `previous` and `current`, or that are in one alone.
fn changed(
    previous: &BTreeMap<String, Option<u64>>,
    current: &BTreeMap<String, u64>,
) -> Vec<String> {
    let mut changed: Vec<String> = current
        .iter()
        .filter(|(name, hash)| previous.get(*name) != Some(&Some(**hash)))
        .map(|(name, _)| name.clone())
        .collect();
    changed.extend(
        previous
            .keys()
            .filter(|name| !current.contains_key(*name))
            .cloned(),
    );
    changed
}

fn remove_file(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}

/// Removes from `debug`, the profile directory of a target, what cargo compiled of each crate of
/// `crates`: its package's directory under `build`, which holds its fingerprints and outputs,
/// and its incremental sessions.
pub(in crate::driver) fn purge(debug: &Path, crates: &[String]) -> Result<(), String> {
    let kinds: [(&str, fn(&str) -> Option<String>); 2] =
        [("build", package_crate), ("incremental", session_crate)];
    for (directory, crate_of) in kinds {
        let directory = debug.join(directory);
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("cannot read {}: {error}", directory.display())),
        };
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
            let Some(name) = entry.file_name().to_str().and_then(crate_of) else {
                continue;
            };
            if crates.contains(&name) {
                let path = entry.path();
                match std::fs::remove_dir_all(&path) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(format!("cannot remove {}: {error}", path.display())),
                }
            }
        }
    }
    Ok(())
}

/// The crate of a package's directory under `build`, which is named for the package.
fn package_crate(directory: &str) -> Option<String> {
    Some(directory.replace('-', "_"))
}

/// The crate of an incremental session's directory, `<crate>-<hash>`.
fn session_crate(directory: &str) -> Option<String> {
    directory
        .rsplit_once('-')
        .map(|(crate_name, _)| crate_name.to_owned())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{changed, package_crate, read_injected, session_crate, written_injected};

    #[test]
    fn a_crate_is_purged_only_where_its_manifests_changed() {
        let current = BTreeMap::from([
            ("chrono".to_owned(), 1_u64),
            ("evenframe_core".to_owned(), 2),
            ("toml".to_owned(), 3),
        ]);
        let previous = read_injected(&written_injected(&BTreeMap::from([
            ("chrono".to_owned(), 1_u64),
            ("evenframe_core".to_owned(), 5),
            ("uuid".to_owned(), 4),
        ])));
        let mut purged = changed(&previous, &current);
        purged.sort();
        assert_eq!(purged, ["evenframe_core", "toml", "uuid"]);
    }

    #[test]
    fn a_crate_kept_without_a_hash_is_purged() {
        let current = BTreeMap::from([("chrono".to_owned(), 1_u64)]);
        assert_eq!(changed(&read_injected("chrono\n"), &current), ["chrono"]);
    }

    #[test]
    fn a_directory_names_its_crate_exactly() {
        assert_eq!(
            package_crate("aho-corasick").as_deref(),
            Some("aho_corasick")
        );
        assert_eq!(
            session_crate("surrealdb_core-2lv2qz0f4w3z6").as_deref(),
            Some("surrealdb_core")
        );
        assert_ne!(
            package_crate("evenframe_core").as_deref(),
            Some("evenframe")
        );
        assert_ne!(package_crate("toml_edit").as_deref(), Some("toml"));
    }
}
