//! What the manifests say is written into a crate an island's session compiles, at the files the
//! session reads: those the analysis read, or, for a package the island compiles a copy of
//! (`copies.rs`), the copy's.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{Hosted, Injection, Manifest, Position, SourceFile};
use rydshift_ir::island::shim::rooted::{reached_crates, standard_names};
use rydshift_ir::island::shim::{payloads_module, record_injections, wire_files, wire_module};

use super::copies::{copied_position, is_copy};
use super::session::{given_root, source_files};
use super::{DEPENDENCIES, HOSTED, own_manifests, read_json};
use crate::driver::tool::for_target;

/// What is written into the crate whose manifest is kept as `name`, compiled with `args`: its
/// manifest when it has an island of its own, the source file of its root module, what is
/// written into its source and the files served beside it. A crate the host compiles, a build
/// script's or a procedural macro's, has nothing written into it for codecs alone.
pub(super) type Written = (Option<Manifest>, PathBuf, Vec<Injection>, Vec<SourceFile>);

pub(super) fn find_written(
    manifests: &Path,
    role: Role<'_>,
    name: &str,
    args: &[String],
) -> Result<Option<Written>, String> {
    let Some((manifest, root, injections, files)) = kept_written(manifests, role, name)? else {
        return Ok(None);
    };
    if manifest.is_none() && !for_target(args) {
        return Ok(None);
    }
    let directory = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
    let written = match directory {
        Some(copy) if is_copy(&copy) => {
            let Some(moved) = Moved::of(&root, &copy, args)? else {
                return Ok(None);
            };
            (
                manifest,
                moved.path(&root)?,
                moved.injections(injections)?,
                moved.files(files)?,
            )
        }
        Some(_) | None => (manifest, root, injections, files),
    };
    // Another version of the crate has the same name, and nothing is written into it.
    Ok(given_root(args, &written.1).is_some().then_some(written))
}

/// What a crate is to the island it is compiled for.
#[derive(Clone, Copy)]
pub(super) enum Role<'name> {
    /// A crate of this package, whose island it is.
    Package(&'name str),
    Dependency,
}

impl Role<'_> {
    /// Where in `manifests` the manifest of a crate in this role is.
    pub(super) fn directory(self, manifests: &Path) -> PathBuf {
        match self {
            Role::Package(package) => own_manifests(manifests, package),
            Role::Dependency => manifests.join(DEPENDENCIES),
        }
    }
}

/// What the manifests kept as `name` of a crate that is `role` say is written, at the files the
/// analysis read.
pub(super) fn kept_written(
    manifests: &Path,
    role: Role<'_>,
    name: &str,
) -> Result<Option<Written>, String> {
    let path = role.directory(manifests).join(name);
    if path.is_file() {
        let manifest: Manifest = read_json(&path)?;
        let mut injections = manifest.injections.clone();
        injections.extend(record_injections(
            manifest.records.iter().map(|(_, record)| record),
        ));
        rooted_names(&mut injections, &manifest.root);
        return Ok(Some((
            Some(manifest.clone()),
            manifest.root,
            injections,
            manifest.files,
        )));
    }
    let hosted = manifests.join(HOSTED).join(name);
    if !hosted.is_file() {
        return Ok(None);
    }
    let written: Hosted = read_json(&hosted)?;
    let mut injections = record_injections(written.records.iter().map(|(_, record)| record));
    for source in [wire_module(), payloads_module(&[])] {
        injections.push(Injection {
            file: written.root.clone(),
            position: Position::End,
            source,
        });
    }
    rooted_names(&mut injections, &written.root);
    let files = wire_files(&written.root);
    Ok(Some((None, written.root, injections, files)))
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
/// only as a dependency's dependency: one whose types a dependency re-exports.
pub(super) fn reached(args: &[String], injections: &[Injection]) -> Vec<String> {
    let given: BTreeSet<&str> = values(args, "--extern")
        .map(|given| given.split_once('=').map_or(given, |(name, _)| name))
        .map(|name| name.rsplit(':').next().unwrap_or(name))
        .chain(["core", "std"])
        .collect();
    let named = reached_crates(injections.iter().map(|injection| injection.source.as_str()));
    if named.is_subset(&given) {
        return Vec::new();
    }
    values(args, "-L")
        .filter_map(|searched| searched.strip_prefix("dependency="))
        .flat_map(|directory| ["-L".to_owned(), format!("crate={directory}")])
        .collect()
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
    /// The package of the crate whose root the analysis read at `root`, copied to `copy`, where
    /// rustc is given that root of it.
    fn of(root: &Path, copy: &Path, args: &[String]) -> Result<Option<Moved>, String> {
        let copy = resolved(copy)?;
        for given in source_files(args) {
            let given = resolved(given)?;
            let Ok(relative) = given.strip_prefix(&copy) else {
                continue;
            };
            if !root.ends_with(relative) {
                continue;
            }
            let analysed = root.ancestors().nth(relative.components().count());
            // A copy's directory is named for its package's version, as the registry's is.
            if let Some(analysed) = analysed
                && analysed.file_name() == copy.file_name()
            {
                return Ok(Some(Moved {
                    analysed: analysed.to_path_buf(),
                    copy,
                }));
            }
        }
        Ok(None)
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
                    Position::Brace(offset) => {
                        let text = std::fs::read_to_string(&injection.file).map_err(|error| {
                            format!("cannot read {}: {error}", injection.file.display())
                        })?;
                        Position::Brace(copied_position(&text, offset))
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

fn resolved(path: &Path) -> Result<PathBuf, String> {
    std::fs::canonicalize(path).map_err(|error| format!("cannot find {}: {error}", path.display()))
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
        assert!(reached(&args, &[naming("facade"), naming("core")]).is_empty());
        assert_eq!(reached(&args, &[naming("base")]), ["-L", "crate=deps"]);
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
        let given = copy.join("src/lib.rs").to_string_lossy().into_owned();
        let found = Moved::of(&root, &copy, std::slice::from_ref(&given));
        let other = Moved::of(
            Path::new("/registry/surrealdb-types-3.0.0/src/lib.rs"),
            &copy,
            &[given],
        );
        let offset = text.rfind('}').expect("a brace");
        let moved = found.expect("the files resolve").map(|moved| {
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
        assert!(other.expect("the files resolve").is_none());
    }
}
