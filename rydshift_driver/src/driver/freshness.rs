//! What the analysis of a build's crates depends on besides their source: the compiler that
//! analysed them and how the build is configured. Cargo keeps a dependency it compiled once as
//! long as its source is the same, so a target directory analysed by another compiler, or for
//! another configuration, has its analysis cleared.

use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;

/// Sampled prefix/suffix width per executable when fingerprinting for freshness.
const SAMPLE_BYTES: usize = 4096;

/// Hashes an executable's length, modification timestamp, and leading/trailing sample bytes
/// instead of reading tens of megabytes on every build.
fn hash_executable(path: &Path, hasher: &mut DefaultHasher) -> Result<(), String> {
    let mut file =
        File::open(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let meta = file
        .metadata()
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let len = meta.len();
    len.hash(hasher);
    if let Ok(modified) = meta.modified()
        && let Ok(duration) = modified.duration_since(UNIX_EPOCH)
    {
        duration.as_secs().hash(hasher);
        duration.subsec_nanos().hash(hasher);
    }
    let mut buffer = [0u8; SAMPLE_BYTES];
    let head_len = usize::try_from(len.min(u64::try_from(SAMPLE_BYTES).unwrap_or(0))).unwrap_or(0);
    if let Some(head) = buffer.get_mut(..head_len) {
        file.read_exact(head)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        head.hash(hasher);
    }
    let sample_u64 = u64::try_from(SAMPLE_BYTES).unwrap_or(0);
    if len > sample_u64 {
        let tail_offset = len.saturating_sub(sample_u64);
        file.seek(SeekFrom::Start(tail_offset))
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        file.read_exact(&mut buffer)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        buffer.hash(hasher);
    }
    Ok(())
}

/// Short deterministic directory key for a build configuration so switching backends,
/// island modes, features, or translation settings does not wipe other configurations' caches.
pub(super) fn configuration_key(configuration: &[&str]) -> String {
    let mut hasher = DefaultHasher::new();
    configuration.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The stamp of an analysis by the executables at `executables`, the driver and its back end, of
/// a build configured as `configuration`.
pub(super) fn analysis_stamp(
    executables: &[&Path],
    configuration: &[&str],
) -> Result<String, String> {
    let mut hasher = DefaultHasher::new();
    for executable in executables {
        hash_executable(executable, &mut hasher)?;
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
