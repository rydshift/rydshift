//! What the analysis of a build's crates depends on besides their source: the compiler that
//! analysed them and how the build is configured. Cargo keeps a dependency it compiled once as
//! long as its source is the same, so a target directory analysed by another compiler, or for
//! another configuration, has its analysis cleared (`resume.rs`). The driver is known by the sources its
//! analysis is compiled from, which its build script hashes (`build/sources.rs`), so a driver
//! rebuilt for what runs around the analysis alone keeps what it analysed; the back end by its
//! executable.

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

/// The hash of the sources the driver's analysis is compiled from.
pub(super) const ANALYSIS_SOURCES: &str = env!("RYDSHIFT_ANALYSIS_SOURCES");

/// The hash of all the driver's sources.
pub(super) const DRIVER_SOURCES: &str = env!("RYDSHIFT_DRIVER_SOURCES");

/// Short deterministic directory key for a build configuration so switching backends,
/// island modes, features, or translation settings does not wipe other configurations' caches.
pub(super) fn configuration_key(configuration: &[&str]) -> String {
    let mut hasher = DefaultHasher::new();
    configuration.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The stamp of what the executables at `executables` and a driver that `configuration` names by
/// its sources make of a build configured so.
pub(super) fn stamp(executables: &[&Path], configuration: &[&str]) -> Result<String, String> {
    let mut hasher = DefaultHasher::new();
    for executable in executables {
        hash_executable(executable, &mut hasher)?;
    }
    configuration.hash(&mut hasher);
    Ok(format!("{:016x}", hasher.finish()))
}

/// The build script's hashing of the sources, which the tests hold to its rules.
#[cfg(test)]
#[path = "../../build/sources.rs"]
mod sources;

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{sources, stamp};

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
        let first = stamp(&both, &["islands", "", "registry"])?;
        assert_eq!(stamp(&both, &["islands", "", "registry"])?, first);
        assert_ne!(stamp(&both, &["no islands", "", "registry"])?, first);
        assert_ne!(stamp(&both, &["islands", "forced", "registry"])?, first);
        assert_ne!(stamp(&both, &["islands", "", "another"])?, first);
        // The parts of the configuration are told apart, not run together.
        assert_ne!(stamp(&both, &["ab", "c"])?, stamp(&both, &["a", "bc"])?);
        write(&plugin, "another back end")?;
        assert_ne!(stamp(&both, &["islands", "", "registry"])?, first);
        write(&plugin, "one back end")?;
        write(&exe, "another compiler")?;
        assert_ne!(stamp(&both, &["islands", "", "registry"])?, first);
        assert!(stamp(&[&directory.join("absent")], &[]).is_err());
        std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())
    }

    #[test]
    fn a_comment_or_a_blank_line_changes_no_source() {
        let source =
            "/// A doc.\nfn one() -> u8 { // trailing\n\n    /* a /* nested */ block */ 1 }\n";
        assert_eq!(
            sources::without_comments(source),
            "fn one() -> u8 {\n     1 }\n"
        );
    }

    #[test]
    fn a_literal_keeps_what_looks_like_a_comment() {
        let source = "let a = \"// kept\";\nlet b = r#\"/* kept \"# */\"#;\nlet c = '/'; let d: &'static str = \"x\\\"// kept\";\n";
        assert_eq!(sources::without_comments(source), source);
    }

    #[test]
    fn a_comment_edit_keeps_the_hash_and_a_code_edit_changes_it() -> Result<(), String> {
        let directory = scratch("sources")?;
        let file = directory.join("one.rs");
        let hash = |text: &str| -> Result<u64, String> {
            write(&file, text)?;
            let mut hasher = std::hash::DefaultHasher::new();
            sources::hash_file("one.rs", &file, &mut hasher)?;
            Ok(std::hash::Hasher::finish(&hasher))
        };
        let first = hash("fn one() -> u8 { 1 }\n")?;
        assert_eq!(
            hash("/// Says one.\nfn one() -> u8 { 1 } // here\n\n")?,
            first
        );
        assert_ne!(hash("fn one() -> u8 { 2 }\n")?, first);
        std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())
    }

    #[test]
    fn what_runs_around_the_analysis_is_not_analysed() {
        assert!(!sources::analysed("driver/island/session.rs"));
        assert!(!sources::analysed("driver/island/toolchain/unix_net.rs"));
        assert!(!sources::analysed("driver/resume.rs"));
        assert!(!sources::analysed("driver/resume/tests.rs"));
        assert!(sources::analysed("driver/island/toolchain/spec.rs"));
        assert!(sources::analysed("driver/island/mod.rs"));
        assert!(sources::analysed("driver/island/file.rs"));
        assert!(sources::analysed("resolve/mono.rs"));
    }

    #[test]
    fn every_file_left_out_is_in_the_tree() -> Result<(), String> {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let names: Vec<String> = sources::files(&source)?
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        for left_out in sources::AROUND
            .iter()
            .chain(&sources::ISLAND_TOOLCHAIN_READ)
        {
            assert!(names.iter().any(|name| name == left_out), "{left_out}");
        }
        Ok(())
    }
}
