//! What an island's target directory keeps between builds. Cargo sees neither what is written
//! into a crate nor the island's settings, so the directory is emptied when the settings change,
//! and a crate whose manifests changed is removed from it, to be compiled again, as are a
//! package's own where the driver that compiles them changed; every other crate stays compiled, and
//! an island of a build that stopped after it stays built.

use std::collections::BTreeMap;
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::Manifest;

use super::HOSTED;
use super::copies::hash_copies;
use super::patched::hash_patches;
use super::written::{Role, kept_written};
use crate::driver::resume::remove_directory;
use crate::driver::roles::{Units, forget_units};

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

/// Crates something is written into, which are compiled again when it changes.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Injected {
    /// The crates of a package whose islands are its own.
    Package(String),
    /// A dependency with island functions.
    Dependency(String),
    /// A crate with codecs written into it alone, whatever it is to an island.
    Hosted(String),
}

impl Injected {
    fn units(&self) -> Units<'_> {
        match self {
            Injected::Package(name) => Units::Package(name),
            Injected::Dependency(name) => Units::Dependency(name),
            Injected::Hosted(name) => Units::Library(name),
        }
    }

    /// The crates the word `kind` and `name` say, as `Display` writes them.
    fn of(kind: &str, name: &str) -> Option<Injected> {
        let name = name.to_owned();
        match kind {
            "package" => Some(Injected::Package(name)),
            "dependency" => Some(Injected::Dependency(name)),
            "hosted" => Some(Injected::Hosted(name)),
            _ => None,
        }
    }
}

impl fmt::Display for Injected {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Injected::Package(name) => write!(formatter, "package {name}"),
            Injected::Dependency(name) => write!(formatter, "dependency {name}"),
            Injected::Hosted(name) => write!(formatter, "hosted {name}"),
        }
    }
}

/// Readies `kept`, the island's target directory, for a build with the settings `stamp` of an
/// island of `package`, its crates' manifests under `manifests`: emptied where its settings were
/// others, and otherwise rid of each crate whose manifests are not those it was compiled with, and
/// of the package's own where their sessions are not the driver `sessions` names. What was
/// written into another package's own crates is that package's to compare.
pub(super) fn prepare_island_target_dir(
    kept: &Path,
    manifests: &Path,
    package: &str,
    stamp: &str,
    sessions: &str,
) -> Result<(), String> {
    let stamp_file = kept.join("island.stamp");
    let injected_file = kept.join("injected.txt");
    let mut current = injected_crates(manifests, package, sessions)?;
    let stamp_matches = read(&stamp_file)?.is_some_and(|existing| existing == stamp);
    let previous = if stamp_matches {
        read(&injected_file)?
            .map_or_else(|| Some(BTreeMap::new()), |written| read_injected(&written))
    } else {
        None
    };
    match previous {
        Some(previous) => {
            let own = Injected::Package(package.to_owned());
            current.extend(
                previous
                    .iter()
                    .filter(|(injected, _)| {
                        matches!(injected, Injected::Package(_)) && **injected != own
                    })
                    .map(|(injected, hash)| (injected.clone(), *hash)),
            );
            let purged = changed(&previous, &current);
            if purged.is_empty() {
                return Ok(());
            }
            // The list goes before anything it vouches for: a build stopped here purges again.
            let vouched: BTreeMap<Injected, u64> = previous
                .into_iter()
                .filter(|(injected, _)| !purged.contains(injected))
                .collect();
            write(&injected_file, &written_injected(&vouched))?;
            let units: Vec<Units<'_>> = purged.iter().map(Injected::units).collect();
            forget_units(&kept.join("debug"), &units)?;
        }
        None => {
            remove_directory(kept)?;
            std::fs::create_dir_all(kept)
                .map_err(|error| format!("cannot create {}: {error}", kept.display()))?;
            write(&injected_file, "")?;
            write(&stamp_file, stamp)?;
        }
    }
    write(&injected_file, &written_injected(&current))
}

/// Crates something is written into, with a hash of it.
type Hashes = BTreeMap<Injected, u64>;

/// What is written into each crate under `manifests`: the crates of `package`, whose sessions are
/// the driver `sessions` names, the dependencies, and the crates with codecs written into them.
fn injected_crates(manifests: &Path, package: &str, sessions: &str) -> Result<Hashes, String> {
    let mut own = DefaultHasher::new();
    sessions.hash(&mut own);
    let role = Role::Package(package);
    for (_, file) in kept_in(&role.directory(manifests))? {
        hash_written(manifests, role, &file, &mut own)?;
    }
    let mut hashes = BTreeMap::from([(Injected::Package(package.to_owned()), own.finish())]);
    let dependencies = Role::Dependency.directory(manifests);
    for (directory, injected) in [
        (dependencies, Injected::Dependency as fn(String) -> Injected),
        (manifests.join(HOSTED), Injected::Hosted),
    ] {
        for (crate_name, file) in kept_in(&directory)? {
            let mut hasher = DefaultHasher::new();
            hash_written(manifests, Role::Dependency, &file, &mut hasher)?;
            hashes.insert(injected(crate_name), hasher.finish());
        }
    }
    Ok(hashes)
}

/// The crate each manifest in `directory` is of, and the name it is kept as, in order.
fn kept_in(directory: &Path) -> Result<Vec<(String, String)>, String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("cannot read {}: {error}", directory.display())),
    };
    let mut kept = Vec::new();
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
        let Ok(file) = entry.file_name().into_string() else {
            continue;
        };
        let crate_name = file
            .strip_suffix(".json")
            .and_then(|stem| stem.split_once('-'))
            .map(|(_, crate_name)| crate_name.to_owned());
        kept.extend(crate_name.map(|crate_name| (crate_name, file)));
    }
    kept.sort();
    Ok(kept)
}

/// Hashes what compiles the crate kept as `file`: its manifest, but for what was generated of it
/// and where, and what this driver writes into the crate of it, which is no file cargo could look
/// at.
fn hash_written(
    manifests: &Path,
    role: Role<'_>,
    file: &str,
    hasher: &mut DefaultHasher,
) -> Result<(), String> {
    file.hash(hasher);
    let Some((manifest, root, injections, files)) = kept_written(manifests, role, file)? else {
        return Ok(());
    };
    if let Some(manifest) = manifest {
        let compiled = Manifest {
            artifact: PathBuf::new(),
            output: Vec::new(),
            ..manifest
        };
        serde_json::to_string(&compiled)
            .map_err(|error| format!("cannot compare what is written into {file}: {error}"))?
            .hash(hasher);
    }
    root.hash(hasher);
    for injection in injections {
        injection.file.hash(hasher);
        injection.source.hash(hasher);
    }
    for served in files {
        served.path.hash(hasher);
        served.source.hash(hasher);
    }
    Ok(())
}

/// The crates of `injected.txt`, a line each of what they are to an island, their name and the
/// hash of what is written into them, or nothing where it is no such list.
fn read_injected(text: &str) -> Option<Hashes> {
    text.lines()
        .map(|line| {
            let mut parts = line.split(' ');
            let injected = Injected::of(parts.next()?, parts.next()?)?;
            let hash = u64::from_str_radix(parts.next()?, 16).ok()?;
            Some((injected, hash))
        })
        .collect()
}

fn written_injected(crates: &Hashes) -> String {
    crates
        .iter()
        .map(|(injected, hash)| format!("{injected} {hash:016x}\n"))
        .collect()
}

/// The crates whose hashes differ between `previous` and `current`, or that are in one alone.
fn changed(previous: &Hashes, current: &Hashes) -> Vec<Injected> {
    current
        .iter()
        .filter(|(injected, hash)| previous.get(*injected) != Some(*hash))
        .map(|(injected, _)| injected)
        .chain(
            previous
                .keys()
                .filter(|injected| !current.contains_key(*injected)),
        )
        .cloned()
        .collect()
}

/// The text of `path`, where there is one.
fn read(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Hashes, Injected, changed, read_injected, written_injected};

    fn dependency(name: &str) -> Injected {
        Injected::Dependency(name.to_owned())
    }

    #[test]
    fn a_crate_is_purged_only_where_its_manifests_changed() {
        let current: Hashes = BTreeMap::from([
            (dependency("chrono"), 1),
            (dependency("toml"), 3),
            (Injected::Package("evenframe_core".to_owned()), 2),
        ]);
        let written = written_injected(&BTreeMap::from([
            (dependency("chrono"), 1),
            (dependency("uuid"), 4),
            (Injected::Package("evenframe_core".to_owned()), 5),
            (Injected::Hosted("toml".to_owned()), 3),
        ]));
        let previous = read_injected(&written).expect("the list that was written");
        let mut purged = changed(&previous, &current);
        purged.sort();
        assert_eq!(
            purged,
            [
                Injected::Package("evenframe_core".to_owned()),
                dependency("toml"),
                dependency("uuid"),
                Injected::Hosted("toml".to_owned()),
            ]
        );
        assert_eq!(changed(&current, &current), []);
    }

    #[test]
    fn a_list_that_is_not_one_vouches_for_nothing() {
        assert_eq!(read_injected(""), Some(BTreeMap::new()));
        assert_eq!(read_injected("chrono 0000000000000001\n"), None);
        assert_eq!(read_injected("dependency chrono\n"), None);
    }
}
