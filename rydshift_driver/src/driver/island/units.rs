//! What cargo keeps of the crates of a target's islands, and whether each was compiled with what is
//! written into it now. Cargo sees nothing of that, so each crate's session says beside the unit
//! what it wrote: a unit whose crate would have something else written into it is removed, to be
//! compiled again, and every other stays. A unit is known to the packages that link it by its
//! features, as packages of one build may have the same crate with others, and one compiled for a
//! package of another build with features none of this build's has is that build's.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::session::value_of;
use super::written::{Role, written_hash};
use super::{read_json, write_json};
use crate::driver::messages::Artifact;
use crate::driver::roles::{Kept, forget, is_marked, kept_units, unit_of};
use crate::driver::wrapper::features;

/// The file beside what cargo keeps of a crate compiled into an island.
const RECORD: &str = "rydshift-island.json";

/// How a crate was compiled into an island.
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
struct Record {
    features: BTreeSet<String>,
    /// The hash of what was written into it, where something was.
    written: Option<u64>,
    /// The package whose island compiled it.
    #[serde(default)]
    island: Option<String>,
}

/// How an island of a package has a crate it links compiled.
pub(super) struct Expected<'build> {
    /// The package, where the crate is its own.
    pub package: Option<&'build str>,
    /// The package whose island links it.
    pub island: &'build str,
    pub linked: &'build Artifact,
    pub written: Option<u64>,
}

/// Says beside the unit that the crate of `rustc_args` is compiled into the island of the package
/// `island` with what hashes to `written`.
pub(super) fn record(
    rustc_args: &[String],
    written: Option<u64>,
    island: Option<&str>,
) -> Result<(), String> {
    let Some(out_dir) = value_of(rustc_args, "--out-dir") else {
        return Ok(());
    };
    let record = Record {
        features: features(rustc_args).into_iter().collect(),
        written,
        island: island.map(str::to_owned),
    };
    write_json(unit_of(Path::new(out_dir))?, RECORD, &record)
}

/// What the session that compiled the unit at `unit` said of it, where it ran.
fn recorded(unit: &Path) -> Result<Option<Record>, String> {
    let path = unit.join(RECORD);
    if path.is_file() {
        read_json(&path).map(Some)
    } else {
        Ok(None)
    }
}

/// Has cargo forget each unit in `kept`, an island's target directory, that a package of the build
/// `expected` is of would have compiled otherwise.
pub(super) fn forget_changed(kept: &Path, expected: &[Expected<'_>]) -> Result<(), String> {
    for unit in kept_units(&kept.join("debug"))? {
        if !is_as_expected(&unit, recorded(&unit.path)?.as_ref(), expected) {
            forget(&unit.path.join("out"))?;
        }
    }
    Ok(())
}

/// Whether `unit`, compiled as `record` says, is as the packages that link it expect: those that
/// have it with its features, or where an island's target gives it others than the analysis's,
/// any that has the crate. A unit with features none has, compiled for a package outside the
/// build, is that package's.
fn is_as_expected(unit: &Kept, record: Option<&Record>, expected: &[Expected<'_>]) -> bool {
    let package = unit.marked.then_some(unit.package.as_str());
    let of_crate = || {
        expected
            .iter()
            .filter(|expected| expected.package == package && expected.linked.name == unit.name)
    };
    if of_crate().next().is_none() {
        return true;
    }
    // A session that did not get as far as its record compiled nothing.
    let Some(record) = record else {
        return false;
    };
    let is_alike = |expected: &&Expected<'_>| expected.linked.features == record.features;
    if of_crate().any(|expected| is_alike(&expected)) {
        of_crate()
            .filter(is_alike)
            .any(|expected| expected.written == record.written)
    } else if record
        .island
        .as_deref()
        .is_some_and(|island| expected.iter().all(|expected| expected.island != island))
    {
        true
    } else {
        of_crate().any(|expected| expected.written == record.written)
    }
}

/// Has cargo forget each of `artifacts`, the crates of an island in `kept`, that was not compiled
/// with what `manifests` says is written into it: whether there were any.
pub(super) fn forget_others(
    kept: &Path,
    manifests: &Path,
    sessions: &str,
    artifacts: &[Artifact],
) -> Result<bool, String> {
    let mut forgotten = false;
    for artifact in artifacts {
        if !artifact.out_dir.starts_with(kept) {
            continue;
        }
        let role = if is_marked(&artifact.out_dir)? {
            Role::Package
        } else {
            Role::Dependency
        };
        let written = written_hash(manifests, role, &artifact.name, &artifact.root, sessions)?;
        let compiled = recorded(unit_of(&artifact.out_dir)?)?;
        if compiled.is_none_or(|record| record.written != written) {
            forget(&artifact.out_dir)?;
            forgotten = true;
        }
    }
    Ok(forgotten)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use super::{Expected, Record, is_as_expected};
    use crate::driver::messages::Artifact;
    use crate::driver::roles::Kept;

    fn features(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    fn linked(name: &str, enabled: &[&str]) -> Artifact {
        Artifact {
            name: name.to_owned(),
            manifest_path: PathBuf::new(),
            root: PathBuf::new(),
            features: features(enabled),
            out_dir: PathBuf::new(),
            fresh: false,
        }
    }

    #[test]
    fn a_unit_is_held_to_what_the_packages_that_have_its_features_write() {
        let (doubled, tripled) = (linked("lib-low", &["doubled"]), linked("lib-low", &[]));
        let own = linked("lib-app", &[]);
        let expected = [
            Expected {
                package: None,
                island: "app",
                linked: &doubled,
                written: Some(1),
            },
            Expected {
                package: None,
                island: "app",
                linked: &tripled,
                written: None,
            },
            Expected {
                package: Some("app"),
                island: "app",
                linked: &own,
                written: Some(3),
            },
        ];
        let unit = |name: &str, package: &str, marked: bool| Kept {
            path: PathBuf::new(),
            package: package.to_owned(),
            name: name.to_owned(),
            marked,
        };
        let compiled_for = |island: &str, unit: &Kept, enabled: &[&str], written: Option<u64>| {
            let record = Record {
                features: features(enabled),
                written,
                island: Some(island.to_owned()),
            };
            is_as_expected(unit, Some(&record), &expected)
        };
        let is_kept = |unit: &Kept, enabled: &[&str], written: Option<u64>| {
            compiled_for("app", unit, enabled, written)
        };
        let low = unit("lib-low", "low", false);
        assert!(is_kept(&low, &["doubled"], Some(1)));
        assert!(!is_kept(&low, &["doubled"], None));
        assert!(is_kept(&low, &[], None));
        assert!(!is_kept(&low, &[], Some(1)));
        // The features of an island's target may be others than those of the analysis's.
        assert!(is_kept(&low, &["wasi"], Some(1)));
        assert!(!is_kept(&low, &["wasi"], Some(2)));
        assert!(!is_as_expected(&low, None, &expected));
        // A crate of a package and the same crate as a dependency are two.
        assert!(is_kept(&unit("lib-app", "app", true), &[], Some(3)));
        assert!(!is_kept(&unit("lib-app", "app", true), &[], Some(4)));
        assert!(is_kept(&unit("lib-app", "app", false), &[], None));
        // What no package of the build links is another build's.
        assert!(is_kept(&unit("lib-other", "other", false), &[], Some(9)));
        // As is a crate the build links with features no package of it has, which the island of a
        // package outside it compiled.
        assert!(compiled_for("base", &low, &["tripled"], Some(7)));
        assert!(!compiled_for("app", &low, &["tripled"], Some(7)));
    }
}
