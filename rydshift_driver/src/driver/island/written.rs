//! What the manifests say is written into a crate an island's session compiles, at the files the
//! session reads: those the analysis read, or, for a package the island compiles a copy of
//! (`copies.rs`), the copy's.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{Hosted, Injection, Manifest, Position, SourceFile};
use rydshift_ir::island::shim::rooted::{reached_crates, standard_names};
use rydshift_ir::island::shim::trampolines::expanded;
use rydshift_ir::island::shim::{payloads_module, record_injections, wire_files, wire_module};

use super::copies::{copied_position, is_copy};
use super::externs::reached_library;
use super::{DEPENDENCIES, HOSTED, OWN, read_json};
use crate::driver::freshness::DRIVER_SOURCES;
use crate::driver::messages::resolved;
use crate::driver::tool::for_target;

/// What is written into a crate.
pub(super) struct Written {
    /// The crate's manifest, where it has an island of its own.
    pub manifest: Option<Manifest>,
    /// The source file of its root module.
    pub root: PathBuf,
    pub injections: Vec<Injection>,
    /// The files served beside its source.
    pub files: Vec<SourceFile>,
}

/// What a crate is to the island it is compiled for.
#[derive(Clone, Copy)]
pub(super) enum Role {
    /// A crate of the package whose island it is.
    Package,
    Dependency,
}

/// What `manifests` say is written into the crate kept as `name`, which is `role` and compiled with
/// `args`, at the files its session reads. A crate the host compiles, a build script's or a
/// procedural macro's, has nothing written into it.
pub(super) fn find_written(
    manifests: &Path,
    role: Role,
    name: &str,
    args: &[String],
) -> Result<Option<Written>, String> {
    if !for_target(args) {
        return Ok(None);
    }
    for given in source_files(args) {
        let given = resolved(given)?;
        let Some(written) = kept_written(manifests, role, name, &given)? else {
            continue;
        };
        return match Moved::of(&written.root, &given) {
            Some(moved) => moved.written(written).map(Some),
            None => Ok(Some(written)),
        };
    }
    Ok(None)
}

/// The hash of what compiles the crate kept as `name`, which is `role` and whose root is `given`:
/// what is written into it, and for a package's own the driver its sessions are of, which
/// `sessions` names.
pub(super) fn written_hash(
    manifests: &Path,
    role: Role,
    name: &str,
    given: &Path,
    sessions: &str,
) -> Result<Option<u64>, String> {
    let written = kept_written(manifests, role, name, given)?;
    let mut hasher = DefaultHasher::new();
    match (role, &written) {
        (Role::Dependency, None) => return Ok(None),
        (Role::Dependency, Some(_)) => {}
        (Role::Package, _) => sessions.hash(&mut hasher),
    }
    if let Some(written) = written {
        written.hash(name, &mut hasher)?;
    }
    Ok(Some(hasher.finish()))
}

/// The driver that compiles an island's crates and the platforms it tells them of.
pub(super) fn sessions(platforms: &str) -> String {
    format!("{DRIVER_SOURCES} {platforms}")
}

/// What `manifests` say is written into the crate kept as `name`, which is `role` and whose root is
/// `given`, at the files the analysis read. Another version of a crate has the same name, and has
/// what is written into it kept beside.
fn kept_written(
    manifests: &Path,
    role: Role,
    name: &str,
    given: &Path,
) -> Result<Option<Written>, String> {
    let written = kept_unexpanded(manifests, role, name, given)?;
    let Some(mut written) = written else {
        return Ok(None);
    };
    // The island holds as many trampolines of each signature as its crates make functions of it.
    let counts = trampoline_totals(manifests)?;
    for injection in &mut written.injections {
        injection.source = expanded(&injection.source, &counts);
    }
    Ok(Some(written))
}

/// The functions of each signature every crate of the island makes pointers of, together.
fn trampoline_totals(manifests: &Path) -> Result<BTreeMap<String, u64>, String> {
    let mut paths = kept_in(&manifests.join(OWN))?;
    for directory in kept_in(&manifests.join(DEPENDENCIES))? {
        if directory.is_dir() {
            paths.extend(kept_in(&directory)?);
        }
    }
    let manifest_file = |path: &&PathBuf| {
        path.is_file()
            && path
                .extension()
                .is_some_and(|extension| extension == "json")
    };
    let mut totals: BTreeMap<String, u64> = BTreeMap::new();
    for path in paths.iter().filter(manifest_file) {
        let manifest: Manifest = read_json(path)?;
        for (key, count) in manifest.trampolines {
            let total = totals.entry(key).or_default();
            *total = total.saturating_add(count);
        }
    }
    Ok(totals)
}

/// `kept_written`, its trampolines not yet written.
fn kept_unexpanded(
    manifests: &Path,
    role: Role,
    name: &str,
    given: &Path,
) -> Result<Option<Written>, String> {
    let of_crate = |root: &Path| root == given || Moved::of(root, given).is_some();
    let own = match role {
        Role::Package => vec![manifests.join(OWN).join(format!("{name}.json"))],
        Role::Dependency => kept_in(&manifests.join(DEPENDENCIES).join(name))?,
    };
    for path in own.iter().filter(|path| path.is_file()) {
        let manifest: Manifest = read_json(path)?;
        if of_crate(&manifest.root) {
            return Ok(Some(of_manifest(manifest)));
        }
    }
    let hosted = match role {
        Role::Package => Vec::new(),
        Role::Dependency => kept_in(&manifests.join(HOSTED).join(name))?,
    };
    for path in hosted {
        let written: Hosted = read_json(&path)?;
        if of_crate(&written.root) {
            return Ok(Some(of_hosted(&written)));
        }
    }
    Ok(None)
}

/// The files in `directory`, where there is one.
fn kept_in(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let failed = |error: std::io::Error| format!("cannot read {}: {error}", directory.display());
    match std::fs::read_dir(directory) {
        Ok(entries) => entries
            .map(|entry| entry.map(|entry| entry.path()).map_err(failed))
            .collect(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(failed(error)),
    }
}

fn of_manifest(manifest: Manifest) -> Written {
    let mut injections = manifest.injections.clone();
    injections.extend(record_injections(
        manifest.records.iter().map(|(_, record)| record),
    ));
    rooted_names(&mut injections, &manifest.root);
    Written {
        root: manifest.root.clone(),
        injections,
        files: wire_files(&manifest.root, &manifest.tuples),
        manifest: Some(manifest),
    }
}

fn of_hosted(written: &Hosted) -> Written {
    let mut injections = record_injections(written.records.iter().map(|(_, record)| record));
    for source in [wire_module(), payloads_module(&[])] {
        injections.push(Injection {
            file: written.root.clone(),
            position: Position::End,
            source,
        });
    }
    rooted_names(&mut injections, &written.root);
    Written {
        manifest: None,
        root: written.root.clone(),
        injections,
        files: wire_files(&written.root, &written.tuples),
    }
}

impl Written {
    /// Hashes what compiles the crate kept as `name`: its manifest, but for what was generated of
    /// it and where, and what this driver writes into the crate of it, which is no file cargo could
    /// look at.
    fn hash(&self, name: &str, hasher: &mut DefaultHasher) -> Result<(), String> {
        if let Some(manifest) = &self.manifest {
            let compiled = Manifest {
                artifact: PathBuf::new(),
                output: Vec::new(),
                ..manifest.clone()
            };
            serde_json::to_string(&compiled)
                .map_err(|error| format!("cannot compare what is written into {name}: {error}"))?
                .hash(hasher);
        }
        self.root.hash(hasher);
        for injection in &self.injections {
            injection.file.hash(hasher);
            injection.source.hash(hasher);
        }
        for served in &self.files {
            served.path.hash(hasher);
            served.source.hash(hasher);
        }
        Ok(())
    }
}

/// Declares at `root` a name for each crate what is written into the crate reaches, once every
/// injection is known: the island's own, and the codecs other crates write into it.
fn rooted_names(injections: &mut Vec<Injection>, root: &Path) {
    let source = standard_names(injections.iter().map(|injection| injection.source.as_str()));
    injections.push(Injection {
        file: root.to_path_buf(),
        position: Position::End,
        source,
    });
}

/// The arguments that have rustc find each crate `injections` name that cargo names to it in `args`
/// only as a dependency's dependency, one whose types a dependency re-exports: the library the
/// dependencies were compiled against, or, where no record says, wherever dependencies are.
pub(super) fn reached(args: &[String], injections: &[Injection]) -> Result<Vec<String>, String> {
    let given: BTreeSet<&str> = values(args, "--extern")
        .map(|given| given.split_once('=').map_or(given, |(name, _)| name))
        .map(|name| name.rsplit(':').next().unwrap_or(name))
        .chain(["core", "std"])
        .collect();
    let named = reached_crates(injections.iter().map(|injection| injection.source.as_str()));
    let mut reached = Vec::new();
    let mut searched = false;
    for krate in named.difference(&given) {
        match reached_library(args, krate)? {
            Some(library) => {
                reached.extend([
                    "--extern".to_owned(),
                    format!("{krate}={}", library.display()),
                ]);
            }
            None if !searched => {
                searched = true;
                reached.extend(
                    values(args, "-L")
                        .filter_map(|searched| searched.strip_prefix("dependency="))
                        .flat_map(|directory| ["-L".to_owned(), format!("crate={directory}")]),
                );
            }
            None => {}
        }
    }
    Ok(reached)
}

/// The files of Rust source among `args`.
pub(super) fn source_files(args: &[String]) -> impl Iterator<Item = &Path> {
    args.iter()
        .map(Path::new)
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
}

/// The crate's root as rustc is given it among `args`: the file that resolves to `root`.
pub(super) fn given_root<'args>(args: &'args [String], root: &Path) -> Option<&'args Path> {
    source_files(args)
        .find(|path| std::fs::canonicalize(path).is_ok_and(|resolved| resolved == root))
}

/// Every value rustc is given for `flag` among `args`.
fn values<'args>(args: &'args [String], flag: &'args str) -> impl Iterator<Item = &'args str> {
    args.iter()
        .zip(args.iter().skip(1))
        .filter(move |(name, _)| *name == flag)
        .map(|(_, value)| value.as_str())
}

/// A package the analysis read in one directory and the island compiles from a copy in another.
struct Moved {
    analysed: PathBuf,
    copy: PathBuf,
}

impl Moved {
    /// The package of the crate whose root the analysis read at `root`, where `given`, the root
    /// rustc is given, is that of an island's copy of it.
    fn of(root: &Path, given: &Path) -> Option<Moved> {
        let copy = given.ancestors().find(|directory| is_copy(directory))?;
        let relative = given.strip_prefix(copy).ok()?;
        let analysed = root.ancestors().nth(relative.components().count())?;
        // A copy's directory is named for its package's version, as the registry's is.
        (root.ends_with(relative) && analysed.file_name() == copy.file_name()).then(|| Moved {
            analysed: analysed.to_path_buf(),
            copy: copy.to_path_buf(),
        })
    }

    /// `written` at the files of the copy.
    fn written(&self, written: Written) -> Result<Written, String> {
        Ok(Written {
            manifest: written.manifest,
            root: self.path(&written.root)?,
            injections: self.injections(written.injections)?,
            files: self.files(written.files)?,
        })
    }

    /// Where the copy has the file the analysis read at `path`.
    fn path(&self, path: &Path) -> Result<PathBuf, String> {
        path.strip_prefix(&self.analysed)
            .map(|relative| self.copy.join(relative))
            .map_err(|error| {
                format!(
                    "rydshift: {} is not in the package an island compiles a copy of: {error}",
                    path.display()
                )
            })
    }

    /// `injections` into the files of the copy, each at the place it has in the copy's text.
    fn injections(&self, injections: Vec<Injection>) -> Result<Vec<Injection>, String> {
        injections
            .into_iter()
            .map(|injection| {
                let position = match injection.position {
                    Position::Brace(offset) | Position::After(offset) | Position::Block(offset) => {
                        let text = std::fs::read_to_string(&injection.file).map_err(|error| {
                            format!("cannot read {}: {error}", injection.file.display())
                        })?;
                        let copied = copied_position(&text, offset);
                        match injection.position {
                            Position::After(_) => Position::After(copied),
                            Position::Block(_) => Position::Block(copied),
                            Position::Brace(_)
                            | Position::End
                            | Position::IslandValuesModule
                            | Position::IslandValues => Position::Brace(copied),
                        }
                    }
                    Position::End | Position::IslandValuesModule | Position::IslandValues => {
                        injection.position
                    }
                };
                Ok(Injection {
                    file: self.path(&injection.file)?,
                    position,
                    source: injection.source,
                })
            })
            .collect()
    }

    /// `files`, served beside the copy's.
    fn files(&self, files: Vec<SourceFile>) -> Result<Vec<SourceFile>, String> {
        files
            .into_iter()
            .map(|file| {
                Ok(SourceFile {
                    path: self.path(&file.path)?,
                    source: file.source,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use rydshift_ir::island::manifest::{Injection, Position};

    use super::{Moved, reached};

    #[test]
    fn a_crate_a_dependency_re_exports_is_searched_for_where_dependencies_are() {
        let args = [
            "--extern",
            "facade=libfacade.rmeta",
            "-L",
            "dependency=deps",
        ]
        .map(str::to_owned);
        let naming = |krate: &str| Injection {
            file: PathBuf::new(),
            position: Position::End,
            source: format!("impl crate::__rydshift_extern_{krate}::Codec for u8 {{}}"),
        };
        assert_eq!(
            reached(&args, &[naming("facade"), naming("core")]),
            Ok(Vec::new())
        );
        assert_eq!(
            reached(&args, &[naming("base")]),
            Ok(["-L", "crate=deps"].map(str::to_owned).to_vec())
        );
    }

    #[test]
    fn what_is_written_into_a_copied_package_is_written_into_its_copy() {
        let scratch = std::env::temp_dir().join(format!("rydshift-moved-{}", std::process::id()));
        let analysed = scratch.join("registry").join("surrealdb-types-4.0.1");
        let copy = scratch.join("copies").join("surrealdb-types-4.0.1");
        let text = "#[cfg(target_family = \"wasm\")]\nmod web {}\nmod kept {}\n";
        let copied = text.replace(
            "target_family = \"wasm\"",
            "all(target_family = \"wasm\", not(target_os = \"wasi\"))",
        );
        for (directory, text) in [(&analysed, text), (&copy, copied.as_str())] {
            std::fs::create_dir_all(directory.join("src")).expect("a directory");
            std::fs::write(directory.join("src/lib.rs"), text).expect("a file");
        }
        let root = analysed.join("src/lib.rs");
        let given = copy.join("src/lib.rs");
        let found = Moved::of(&root, &given);
        let other = Moved::of(
            Path::new("/registry/surrealdb-types-3.0.0/src/lib.rs"),
            &given,
        );
        let offset = text.rfind('}').expect("a brace");
        let moved = found.map(|moved| {
            moved.injections(vec![Injection {
                file: root,
                position: Position::Brace(u64::try_from(offset).expect("a small offset")),
                source: "fn written() {}".to_owned(),
            }])
        });
        std::fs::remove_dir_all(&scratch).expect("the scratch directory");
        let brace = copied.rfind('}').expect("a brace");
        let injections = moved
            .expect("the copy's package")
            .expect("the file is read");
        let places: Vec<(PathBuf, Position)> = injections
            .into_iter()
            .map(|injection| (injection.file, injection.position))
            .collect();
        assert_eq!(
            places,
            [(
                copy.join("src/lib.rs"),
                Position::Brace(u64::try_from(brace).expect("a small offset"))
            )]
        );
        assert!(other.is_none());
    }
}
