//! What the analysis of a build's crates depends on besides their source: the compiler that
//! analysed them and how the build is configured. Cargo keeps a dependency it compiled once as
//! long as its source is the same, so a target directory analysed by another compiler, or for
//! another configuration, has its analysis cleared.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

/// The stamp of an analysis by the executables at `executables`, the driver and its back end, of
/// a build configured as `configuration`.
pub(super) fn analysis_stamp(
    executables: &[&Path],
    configuration: &[&str],
) -> Result<String, String> {
    let mut hasher = DefaultHasher::new();
    for executable in executables {
        let bytes = std::fs::read(executable)
            .map_err(|error| format!("cannot read {}: {error}", executable.display()))?;
        bytes.hash(&mut hasher);
    }
    configuration.hash(&mut hasher);
    Ok(format!("{:016x}", hasher.finish()))
}

/// The file the stamp of the analysis under `target_dir` is kept in.
fn stamp_file(target_dir: &Path) -> std::path::PathBuf {
    target_dir.join("analysis.stamp")
}

/// Clears what was analysed under `target_dir` for the target `host`, and the IR each crate
/// kept in `links`, when the analysis there has another stamp than `stamp`. Nothing is created:
/// the directory is cargo's, and cargo cleans only one it made itself.
pub(super) fn refresh(
    target_dir: &Path,
    host: &str,
    links: &Path,
    stamp: &str,
) -> Result<(), String> {
    let stamp_file = stamp_file(target_dir);
    match std::fs::read_to_string(&stamp_file) {
        Ok(kept) if kept == stamp => return Ok(()),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot read {}: {error}", stamp_file.display())),
    }
    for directory in [&target_dir.join(host), links] {
        match std::fs::remove_dir_all(directory) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot empty {}: {error}", directory.display())),
        }
    }
    Ok(())
}

/// Keeps `stamp` as the stamp of the analysis under `target_dir`, once cargo has analysed there.
pub(super) fn keep(target_dir: &Path, stamp: &str) -> Result<(), String> {
    let stamp_file = stamp_file(target_dir);
    std::fs::write(&stamp_file, stamp)
        .map_err(|error| format!("cannot write {}: {error}", stamp_file.display()))
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{analysis_stamp, keep, refresh};

    /// A directory of its own for `test`, empty.
    fn scratch(test: &str) -> Result<PathBuf, String> {
        let directory =
            std::env::temp_dir().join(format!("rydshift-freshness-{test}-{}", std::process::id()));
        match std::fs::remove_dir_all(&directory) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot empty {}: {error}", directory.display())),
        }
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        Ok(directory)
    }

    fn write(path: &Path, text: &str) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        std::fs::write(path, text).map_err(|error| error.to_string())
    }

    #[test]
    fn the_stamp_follows_the_compiler_and_the_configuration() -> Result<(), String> {
        let directory = scratch("stamp")?;
        let exe = directory.join("rydshift");
        let plugin = directory.join("plugin");
        write(&exe, "one compiler")?;
        write(&plugin, "one back end")?;
        let both: [&Path; 2] = [&exe, &plugin];
        let first = analysis_stamp(&both, &["islands", "", "registry"])?;
        assert_eq!(analysis_stamp(&both, &["islands", "", "registry"])?, first);
        assert_ne!(
            analysis_stamp(&both, &["no islands", "", "registry"])?,
            first
        );
        assert_ne!(
            analysis_stamp(&both, &["islands", "forced", "registry"])?,
            first
        );
        assert_ne!(analysis_stamp(&both, &["islands", "", "another"])?, first);
        // The parts of the configuration are told apart, not run together.
        assert_ne!(
            analysis_stamp(&both, &["ab", "c"])?,
            analysis_stamp(&both, &["a", "bc"])?
        );
        write(&plugin, "another back end")?;
        assert_ne!(analysis_stamp(&both, &["islands", "", "registry"])?, first);
        write(&plugin, "one back end")?;
        write(&exe, "another compiler")?;
        assert_ne!(analysis_stamp(&both, &["islands", "", "registry"])?, first);
        assert!(analysis_stamp(&[&directory.join("absent")], &[]).is_err());
        std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())
    }

    #[test]
    fn another_stamp_clears_the_analysis_and_the_same_keeps_it() -> Result<(), String> {
        let target = scratch("refresh")?;
        let links = target.join("rydshift/links");
        let analysed = target.join("host-triple/debug/libdep.rmeta");
        let other = target.join("debug/build-script");
        let fill = || -> Result<(), String> {
            write(&analysed, "analysis")?;
            write(&links.join("lib-0.json"), "{}")?;
            write(&other, "kept")
        };

        // A target directory with no stamp was analysed by whatever, and is cleared.
        fill()?;
        refresh(&target, "host-triple", &links, "first")?;
        assert!(!analysed.exists() && !links.exists());
        assert!(other.exists());

        fill()?;
        keep(&target, "first")?;
        refresh(&target, "host-triple", &links, "first")?;
        assert!(analysed.exists() && links.exists());

        refresh(&target, "host-triple", &links, "second")?;
        assert!(!analysed.exists() && !links.exists());
        assert!(other.exists());

        // Nothing to clear is not a failure.
        refresh(&target, "host-triple", &links, "third")?;
        std::fs::remove_dir_all(&target).map_err(|error| error.to_string())
    }
}
