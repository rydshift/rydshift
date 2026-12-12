//! Packages whose manifests leave a WASI build without the dependencies a unix build has, or
//! whose code reads WASI as the browser, compiled for an island from copies that read otherwise:
//! rustls-platform-verifier reads the system's certificates through rustls-native-certs, and
//! rustls-native-certs finds them through openssl-probe; surrealdb's packages take the wasm family
//! for the browser, so in their copies it is the wasm family other than WASI, whose code is their
//! native code. Each copy is made under the island's target directory, a file written only where
//! it differs so cargo keeps what it compiled, and cargo takes it in place of the registry's,
//! resolving into a lockfile of the island's own so the package's stays as it is. Their sources
//! are patched as any crate's (`patched/`).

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

/// surrealdb's build script, which has its remote engines compiled for native targets and the
/// browser's.
const SURREALDB: [Replacement; 1] = [once(
    &["build.rs"],
    "family.contains(\"wasm\"));",
    "family.contains(\"wasm\")) && target_os != \"wasi\";",
)];

/// How a copy's predicates of the wasm family read.
#[derive(Clone, Copy, Hash)]
enum Family {
    /// As they are written.
    Kept,
    /// As the wasm family other than WASI, in every source file and the manifest.
    WithoutWasi,
}

/// The predicate of the wasm family, and what it reads as in a copy of `Family::WithoutWasi`.
const WASM: &str = "target_family = \"wasm\"";
const WASM_WITHOUT_WASI: &str = "all(target_family = \"wasm\", not(target_os = \"wasi\"))";

/// A package an island compiles a copy of, as its manifest names it.
#[derive(Hash)]
struct Copied {
    name: &'static str,
    family: Family,
    replacements: &'static [Replacement],
}

const fn surrealdb(name: &'static str) -> Copied {
    Copied {
        name,
        family: Family::WithoutWasi,
        replacements: &[],
    }
}

const COPIED: [Copied; 13] = [
    Copied {
        name: "rustls-platform-verifier",
        family: Family::Kept,
        replacements: &VERIFIER,
    },
    Copied {
        name: "rustls-native-certs",
        family: Family::Kept,
        replacements: &NATIVE_CERTS,
    },
    Copied {
        name: "surrealdb",
        family: Family::WithoutWasi,
        replacements: &SURREALDB,
    },
    surrealdb("surrealdb-common"),
    surrealdb("surrealdb-core"),
    surrealdb("surrealdb-datastore"),
    surrealdb("surrealdb-diskann"),
    surrealdb("surrealdb-engine-local"),
    surrealdb("surrealdb-expr"),
    surrealdb("surrealdb-idx"),
    surrealdb("surrealdb-kvs"),
    surrealdb("surrealdb-kvs-mem"),
    surrealdb("surrealdb-types"),
];

/// The directory under the island's target directory the copies are in.
const COPIES: &str = "copies";

/// Whether the package in `directory` is one of the copies, each in a directory named for it and
/// its version.
pub(super) fn is_copy(directory: &Path) -> bool {
    directory.parent().and_then(Path::file_name) == Some(COPIES.as_ref())
        && directory
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                COPIED.iter().any(|copied| {
                    name.strip_prefix(copied.name)
                        .is_some_and(|rest| rest.starts_with('-'))
                })
            })
}

/// The sources cargo names crates.io by, which a copy is put in place of.
const CRATES_IO: [&str; 2] = [
    "registry+https://github.com/rust-lang/crates.io-index",
    "sparse+https://index.crates.io/",
];

/// Hashes every replacement of a manifest, so an island compiled with others is compiled again.
pub(super) fn hash_copies(hasher: &mut impl Hasher) {
    COPIED.hash(hasher);
    (WASM, WASM_WITHOUT_WASI).hash(hasher);
}

/// Where a copy has what is at the byte `offset` of a source file that reads `text`, whose
/// predicates of the wasm family are longer in the copy. No replacement is of a file of Rust
/// source other than a build script.
pub(super) fn copied_position(text: &str, offset: u64) -> u64 {
    let before = usize::try_from(offset)
        .ok()
        .and_then(|offset| text.get(..offset))
        .map_or(0, |before| before.matches(WASM).count());
    let longer = WASM_WITHOUT_WASI.len().saturating_sub(WASM.len());
    u64::try_from(before.saturating_mul(longer))
        .unwrap_or(u64::MAX)
        .saturating_add(offset)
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

/// The text of the file at `relative` under a copy of `copied`, from `bytes`, its source's: its
/// predicates of the wasm family read as the copy reads them, and the replacements of the file
/// made. `made` counts the edits made, which a copy that makes none is refused for.
fn copied_file(
    package: &str,
    copied: &Copied,
    source: &Path,
    relative: &Path,
    bytes: Vec<u8>,
    made: &mut usize,
) -> Result<Vec<u8>, String> {
    let rewritten = matches!(copied.family, Family::WithoutWasi)
        && (relative
            .extension()
            .is_some_and(|extension| extension == "rs")
            || relative == Path::new("Cargo.toml"));
    let replacements: Vec<&Replacement> = copied
        .replacements
        .iter()
        .filter(|replacement| replacement.file.iter().collect::<PathBuf>() == relative)
        .collect();
    if !rewritten && replacements.is_empty() {
        return Ok(bytes);
    }
    let mut text = String::from_utf8(bytes)
        .map_err(|error| format!("cannot copy {}: {error}", source.display()))?;
    if rewritten {
        let found = text.matches(WASM).count();
        *made = made.saturating_add(found);
        text = text.replace(WASM, WASM_WITHOUT_WASI);
    }
    for replacement in replacements {
        let edit = (replacement.from, replacement.to, replacement.times);
        text = super::patched::replaced(text, package, source, &[edit])?;
        *made = made.saturating_add(1);
    }
    Ok(text.into_bytes())
}

/// Copies every file under `from` to the same place under `to`, `relative` under the package's
/// root, each as `copied_file` makes it.
fn copied_directory(
    package: &str,
    copied: &Copied,
    (from, to, relative): (&Path, &Path, &Path),
    made: &mut usize,
) -> Result<(), String> {
    let entries = std::fs::read_dir(from)
        .map_err(|error| format!("cannot read {}: {error}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", from.display()))?;
        let source = entry.path();
        let destination = to.join(entry.file_name());
        let inside = relative.join(entry.file_name());
        let kind = entry
            .file_type()
            .map_err(|error| format!("cannot read {}: {error}", source.display()))?;
        if kind.is_dir() {
            copied_directory(package, copied, (&source, &destination, &inside), made)?;
        } else {
            let bytes = std::fs::read(&source)
                .map_err(|error| format!("cannot read {}: {error}", source.display()))?;
            let bytes = copied_file(package, copied, &source, &inside, bytes, made)?;
            written(&destination, &bytes)?;
        }
    }
    Ok(())
}

/// Copies the package `package` from `from` to `to` as `copied` says, which is refused where the
/// package holds nothing the copy changes.
fn copied_package(package: &str, copied: &Copied, from: &Path, to: &Path) -> Result<(), String> {
    let mut made = 0_usize;
    copied_directory(package, copied, (from, to, Path::new("")), &mut made)?;
    let replaced = copied
        .replacements
        .iter()
        .filter(|replacement| {
            replacement
                .file
                .iter()
                .fold(from.to_path_buf(), |path, part| path.join(part))
                .is_file()
        })
        .count();
    if made == 0 || replaced != copied.replacements.len() {
        return Err(format!(
            "cannot copy {package}: it holds no text the island's copy of it changes"
        ));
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
    let directory = kept.join(COPIES);
    let mut arguments = Vec::new();
    for package in &metadata.packages {
        let from_crates_io = package
            .source
            .as_deref()
            .is_some_and(|source| CRATES_IO.contains(&source));
        let Some(copied) = COPIED
            .iter()
            .find(|copied| from_crates_io && copied.name == package.name)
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
            copied,
            source,
            &copy,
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

    use super::{COPIED, Family, copied_file, surrealdb, toml_string};

    #[test]
    fn each_copied_package_changes_what_it_is_copied_for() {
        for copied in &COPIED {
            assert!(
                !copied.replacements.is_empty() || matches!(copied.family, Family::WithoutWasi),
                "{}",
                copied.name
            );
        }
    }

    #[test]
    fn a_copy_without_wasi_reads_the_wasm_family_as_the_browser() {
        let copied = surrealdb("surrealdb-core");
        let mut made = 0;
        let source = b"#[cfg(not(target_family = \"wasm\"))]\nmod cloud;".to_vec();
        let copy = copied_file(
            "surrealdb-core 4.0.1",
            &copied,
            Path::new("lib.rs"),
            Path::new("src/lib.rs"),
            source.clone(),
            &mut made,
        );
        assert_eq!(
            copy,
            Ok(b"#[cfg(not(all(target_family = \"wasm\", not(target_os = \"wasi\"))))]\nmod cloud;".to_vec())
        );
        assert_eq!(made, 1);
        let kept = copied_file(
            "surrealdb-core 4.0.1",
            &copied,
            Path::new("README.md"),
            Path::new("README.md"),
            source.clone(),
            &mut made,
        );
        assert_eq!(kept, Ok(source));
        assert_eq!(made, 1);
    }

    #[test]
    fn a_copy_makes_its_replacements_after_the_family() {
        let copied = COPIED
            .iter()
            .find(|copied| copied.name == "surrealdb")
            .expect("surrealdb is copied");
        let mut made = 0;
        let source =
            b"let wasm = family.contains(\"wasm\"));\nif cfg!(target_family = \"wasm\") {}"
                .to_vec();
        let copy = copied_file(
            "surrealdb 4.0.1",
            copied,
            Path::new("build.rs"),
            Path::new("build.rs"),
            source,
            &mut made,
        );
        assert_eq!(
            copy,
            Ok(b"let wasm = family.contains(\"wasm\")) && target_os != \"wasi\";\nif cfg!(all(target_family = \"wasm\", not(target_os = \"wasi\"))) {}".to_vec())
        );
        assert_eq!(made, 2);
    }

    #[test]
    fn a_path_is_passed_to_cargo_as_a_toml_string() {
        assert_eq!(
            toml_string(Path::new("/target/a \"b\"\\c")),
            Ok("\"/target/a \\\"b\\\"\\\\c\"".to_owned())
        );
    }
}
