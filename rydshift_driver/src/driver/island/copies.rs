//! Packages whose manifests leave a WASI build without the dependencies a unix build has,
//! compiled for an island from copies whose manifests give them: rustls-platform-verifier reads
//! the system's certificates through rustls-native-certs, and rustls-native-certs finds them
//! through openssl-probe. Each copy is made under the island's target directory, a file written
//! only where it differs so cargo keeps what it compiled, and cargo takes it in place of the
//! registry's, resolving into a lockfile of the island's own so the package's stays as it is.
//! Their sources are patched as any crate's (`patched.rs`).

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::super::toolchain::Toolchain;
use super::patched::{Replacement, once};

/// rustls-platform-verifier's dependencies of unix: the system's certificates, and WebPKI.
const VERIFIER: [Replacement; 1] = [Replacement {
    file: &["Cargo.toml"],
    from: "[target.'cfg(all(unix, not(target_os = \"android\"), not(target_vendor = \"apple\"), not(target_arch = \"wasm32\")))'.dependencies.",
    to: "[target.'cfg(any(target_os = \"wasi\", all(unix, not(target_os = \"android\"), not(target_vendor = \"apple\"), not(target_arch = \"wasm32\"))))'.dependencies.",
    times: 2,
}];

/// rustls-native-certs's dependency of unix, which finds the certificates.
const NATIVE_CERTS: [Replacement; 1] = [once(
    &["Cargo.toml"],
    "[target.'cfg(all(unix, not(target_os = \"macos\")))'.dependencies.openssl-probe]",
    "[target.'cfg(any(target_os = \"wasi\", all(unix, not(target_os = \"macos\"))))'.dependencies.openssl-probe]",
)];

/// Each package an island compiles a copy of, as its manifest names it, with its replacements.
const COPIED: [(&str, &[Replacement]); 2] = [
    ("rustls-platform-verifier", &VERIFIER),
    ("rustls-native-certs", &NATIVE_CERTS),
];

/// The sources cargo names crates.io by, which a copy is put in place of.
const CRATES_IO: [&str; 2] = [
    "registry+https://github.com/rust-lang/crates.io-index",
    "sparse+https://index.crates.io/",
];

/// Hashes every replacement of a manifest, so an island compiled with others is compiled again.
pub(super) fn hash_copies(hasher: &mut impl Hasher) {
    COPIED.hash(hasher);
}

/// The parts of `cargo metadata` the copies are made from.
#[derive(Deserialize)]
struct Metadata {
    workspace_root: PathBuf,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    source: Option<String>,
    manifest_path: PathBuf,
}

/// The package graph of the manifest at `manifest_path`, or of the working directory's.
fn metadata(toolchain: &Toolchain, manifest_path: Option<&Path>) -> Result<Metadata, String> {
    let mut cargo = toolchain.cargo();
    cargo.args(["metadata", "--format-version", "1"]);
    if let Some(manifest_path) = manifest_path {
        cargo.arg("--manifest-path").arg(manifest_path);
    }
    let output = cargo
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("cannot read cargo metadata: {error}"))
}

/// `path` as a TOML string, which a JSON string is.
fn toml_string(path: &Path) -> Result<String, String> {
    let text = path
        .to_str()
        .ok_or_else(|| format!("cannot pass {} to cargo: it is not UTF-8", path.display()))?;
    serde_json::to_string(text).map_err(|error| format!("cannot pass {text} to cargo: {error}"))
}

/// Writes `bytes` to `path` where it holds anything else, so an unchanged file keeps its time.
fn written(path: &Path, bytes: &[u8]) -> Result<(), String> {
    match std::fs::read(path) {
        Ok(existing) if existing == bytes => return Ok(()),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    std::fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Copies every file under `from` to the same place under `to`, the files of `replacements` of
/// the package `package` with them made.
fn copied_package(
    package: &str,
    from: &Path,
    to: &Path,
    replacements: &[Replacement],
) -> Result<(), String> {
    let entries = std::fs::read_dir(from)
        .map_err(|error| format!("cannot read {}: {error}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", from.display()))?;
        let source = entry.path();
        let destination = to.join(entry.file_name());
        let kind = entry
            .file_type()
            .map_err(|error| format!("cannot read {}: {error}", source.display()))?;
        if kind.is_dir() {
            copied_package(package, &source, &destination, &[])?;
        } else {
            let bytes = std::fs::read(&source)
                .map_err(|error| format!("cannot read {}: {error}", source.display()))?;
            written(&destination, &bytes)?;
        }
    }
    for replacement in replacements {
        let file = replacement
            .file
            .iter()
            .fold(to.to_path_buf(), |path, part| path.join(part));
        let original = replacement
            .file
            .iter()
            .fold(from.to_path_buf(), |path, part| path.join(part));
        let text = std::fs::read_to_string(&original)
            .map_err(|error| format!("cannot read {}: {error}", original.display()))?;
        let edit = (replacement.from, replacement.to, replacement.times);
        let edited = super::patched::replaced(text, package, &original, &[edit])?;
        written(&file, edited.as_bytes())?;
    }
    Ok(())
}

/// Makes under `kept` a copy of each package of the graph of `manifest_path` that an island
/// compiles from one, and gives the arguments that have cargo compile them: none where the graph
/// holds no such package.
pub(super) fn copies(
    toolchain: &Toolchain,
    manifest_path: Option<&Path>,
    kept: &Path,
) -> Result<Vec<String>, String> {
    let metadata = metadata(toolchain, manifest_path)?;
    let directory = kept.join("copies");
    let mut arguments = Vec::new();
    for package in &metadata.packages {
        let from_crates_io = package
            .source
            .as_deref()
            .is_some_and(|source| CRATES_IO.contains(&source));
        let Some((_, replacements)) = COPIED
            .iter()
            .find(|(name, _)| from_crates_io && *name == package.name)
        else {
            continue;
        };
        let Some(source) = package.manifest_path.parent() else {
            return Err(format!(
                "cannot copy {}: its manifest has no directory",
                package.name
            ));
        };
        let key = format!("{}-{}", package.name, package.version);
        let copy = directory.join(&key);
        copied_package(
            &format!("{} {}", package.name, package.version),
            source,
            &copy,
            replacements,
        )?;
        let key = serde_json::to_string(&key)
            .map_err(|error| format!("cannot pass {key} to cargo: {error}"))?;
        let name = serde_json::to_string(&package.name)
            .map_err(|error| format!("cannot pass {} to cargo: {error}", package.name))?;
        arguments.extend([
            "--config".to_owned(),
            format!("patch.crates-io.{key}.path={}", toml_string(&copy)?),
            "--config".to_owned(),
            format!("patch.crates-io.{key}.package={name}"),
        ]);
    }
    if arguments.is_empty() {
        return Ok(arguments);
    }
    // The copies are resolved into a lockfile of the island's, which starts as the package's.
    let lockfile = directory.join("Cargo.lock");
    match std::fs::read(metadata.workspace_root.join("Cargo.lock")) {
        Ok(bytes) => written(&lockfile, &bytes)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "cannot read the lockfile of {}: {error}",
                metadata.workspace_root.display()
            ));
        }
    }
    arguments.extend([
        "-Zunstable-options".to_owned(),
        "--config".to_owned(),
        format!("resolver.lockfile-path={}", toml_string(&lockfile)?),
    ]);
    Ok(arguments)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{COPIED, toml_string};

    #[test]
    fn each_copied_package_replaces_its_manifest() {
        for (name, replacements) in COPIED {
            assert!(!replacements.is_empty(), "{name}");
            assert!(
                replacements
                    .iter()
                    .all(|replacement| replacement.file == ["Cargo.toml"]),
                "{name}"
            );
        }
    }

    #[test]
    fn a_path_is_passed_to_cargo_as_a_toml_string() {
        assert_eq!(
            toml_string(Path::new("/target/a \"b\"\\c")),
            Ok("\"/target/a \\\"b\\\"\\\\c\"".to_owned())
        );
    }
}
