//! What a back end that is still landing is held to: `tooling/fixtures/landed/<back end>.txt` lists it,
//! one per line, as `<package>::<module>`, `<package>::bin::<binary>`,
//! `<package>::published`, `fail::<fixture>` and `crates::<crate>`. A back end with no such file
//! is held to everything.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::arguments::RunnerError;
use super::process::remove_directory;
use super::suites::{Run, Suite};

pub(super) enum Landed {
    All,
    Listed(BTreeSet<String>),
}

impl Landed {
    /// What the back end `name` is held to.
    pub(super) fn of(root: &Path, name: &str) -> Result<Landed, RunnerError> {
        let path = root
            .join("tooling/fixtures/landed")
            .join(format!("{name}.txt"));
        if !path.is_file() {
            return Ok(Landed::All);
        }
        let text = std::fs::read_to_string(&path).map_err(|error| {
            RunnerError::io(format!("failed to read {}", path.display()), error)
        })?;
        Ok(Landed::Listed(
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .map(str::to_owned)
                .collect(),
        ))
    }

    fn holds(&self, listed: &str) -> bool {
        match self {
            Landed::All => true,
            Landed::Listed(names) => names.contains(listed),
        }
    }

    pub(super) fn module(&self, package: &str, module: &str) -> bool {
        self.holds(&format!("{package}::{module}"))
    }

    pub(super) fn binary(&self, package: &str, binary: &str) -> bool {
        self.holds(&format!("{package}::bin::{binary}"))
    }

    pub(super) fn published(&self, package: &str) -> bool {
        self.holds(&format!("{package}::published"))
    }

    pub(super) fn rejection(&self, fixture: &str) -> bool {
        self.holds(&format!("fail::{fixture}"))
    }

    pub(super) fn layout(&self, krate: &str) -> bool {
        self.holds(&format!("crates::{krate}"))
    }
}

/// What a build of a suite covers: the modules and binaries a run checks, and the fixture modules
/// those reach, which it builds beside them.
#[derive(Clone, Copy)]
pub(super) struct Targets<'run> {
    pub(super) modules: &'run [String],
    pub(super) reached: &'run [String],
    pub(super) binaries: &'run [String],
}

/// The package a back end held to only some of `suite` builds in its place: the suite's own
/// manifest, and a `lib.rs` that declares only the modules `targets` covers and reaches and the
/// private modules they share. Their sources, those of its binaries, and path dependencies are
/// the suite's own through links. Each is a member at its path from the root, so both builds
/// name its source files alike.
pub(super) fn landing_package(
    workspace: &Path,
    root: &Path,
    suite: &Suite,
    targets: &Targets<'_>,
) -> Result<PathBuf, RunnerError> {
    let Targets {
        modules,
        reached,
        binaries,
    } = *targets;
    let original = root.join(suite.directory);
    let package = workspace.join(suite.directory);
    remove_directory(&package)?;
    let source = package.join("src");
    let binary_source = source.join("bin");
    fs::create_dir_all(&binary_source).map_err(|error| {
        RunnerError::io(
            format!("failed to create {}", binary_source.display()),
            error,
        )
    })?;
    let write = |path: &Path, text: &str| {
        fs::write(path, text)
            .map_err(|error| RunnerError::io(format!("failed to write {}", path.display()), error))
    };
    // The root workspace's profiles are what the suite is built with, as a release build's
    // wrapping of the package that asks for it.
    let root_manifest = root.join("Cargo.toml");
    let root_text = fs::read_to_string(&root_manifest).map_err(|error| {
        RunnerError::io(format!("failed to read {}", root_manifest.display()), error)
    })?;
    let manifest = original.join("Cargo.toml");
    let text = fs::read_to_string(&manifest).map_err(|error| {
        RunnerError::io(format!("failed to read {}", manifest.display()), error)
    })?;
    let mut members = BTreeSet::from([suite.directory.to_owned()]);
    let mut linked_dependencies = BTreeSet::new();
    link_dependencies(
        workspace,
        root,
        &original,
        &text,
        &mut members,
        &mut linked_dependencies,
    )?;
    write(
        &workspace.join("Cargo.toml"),
        &format!(
            "[workspace]\nmembers = {:?}\nresolver = \"3\"\n{}{}",
            members.iter().collect::<Vec<_>>(),
            inherited_workspace_tables(&root_text),
            profiles_of(&root_text)
        ),
    )?;
    write(&package.join("Cargo.toml"), &text)?;
    // A suite of binaries alone has no library.
    let declared = if suite.run == Run::Binaries {
        String::new()
    } else {
        let library = original.join("src/lib.rs");
        fs::read_to_string(&library).map_err(|error| {
            RunnerError::io(format!("failed to read {}", library.display()), error)
        })?
    };
    let kept = kept_declarations(&declared, |module| {
        modules.iter().chain(reached).any(|kept| kept == module)
    });
    if suite.run != Run::Binaries {
        write(&source.join("lib.rs"), &(kept.join("\n") + "\n"))?;
    }
    // A private module is what the fixture modules share, which every build of the suite has.
    let shared = kept.iter().filter_map(|line| {
        line.trim()
            .strip_prefix("mod ")
            .and_then(|rest| rest.strip_suffix(';'))
    });
    let mut linked: Vec<(PathBuf, PathBuf)> = Vec::new();
    // The suite's own settings are what every build of it is translated with.
    let settings = original.join("rydshift.toml");
    if settings.is_file() {
        linked.push((settings, package.join("rydshift.toml")));
    }
    for module in modules
        .iter()
        .chain(reached)
        .map(String::as_str)
        .chain(shared)
    {
        linked.push((
            original.join("src").join(format!("{module}.rs")),
            source.join(format!("{module}.rs")),
        ));
        let directory = original.join("src").join(module);
        if directory.is_dir() {
            linked.push((directory, source.join(module)));
        }
    }
    for binary in binaries {
        linked.push((
            original.join("src/bin").join(format!("{binary}.rs")),
            binary_source.join(format!("{binary}.rs")),
        ));
    }
    for (target, link) in linked {
        std::os::unix::fs::symlink(&target, &link).map_err(|error| {
            RunnerError::io(
                format!("failed to link {} to {}", link.display(), target.display()),
                error,
            )
        })?;
    }
    Ok(package)
}

/// The lines of `declared`, a library root, without each `pub mod` whose module `keeps` turns
/// down, and without the attributes and doc comments written on it, which would otherwise apply
/// to the item after it.
fn kept_declarations(declared: &str, keeps: impl Fn(&str) -> bool) -> Vec<&str> {
    let mut kept: Vec<&str> = Vec::new();
    let mut pending: Vec<&str> = Vec::new();
    for line in declared.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("#[") || trimmed.starts_with("///") {
            pending.push(line);
            continue;
        }
        let dropped = trimmed
            .strip_prefix("pub mod ")
            .and_then(|rest| rest.strip_suffix(';'))
            .is_some_and(|module| !keeps(module));
        if !dropped {
            kept.append(&mut pending);
            kept.push(line);
        }
        pending.clear();
    }
    kept.append(&mut pending);
    kept
}

/// The `[profile…]` tables of a workspace's `manifest`, each with its keys.
fn profiles_of(manifest: &str) -> String {
    let mut kept = String::new();
    let mut in_profile = false;
    for line in manifest.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            in_profile = trimmed.starts_with("[profile");
        }
        if in_profile {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

/// Workspace tables a linked member inherits from the root workspace.
fn inherited_workspace_tables(manifest: &str) -> String {
    let mut kept = String::new();
    let mut inherited = false;
    for line in manifest.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            inherited = trimmed.starts_with("[workspace.");
        }
        if inherited {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

/// Links every relative path dependency into the landing workspace at its path from the root.
fn link_dependencies(
    workspace: &Path,
    root: &Path,
    package: &Path,
    manifest: &str,
    members: &mut BTreeSet<String>,
    linked: &mut BTreeSet<PathBuf>,
) -> Result<(), RunnerError> {
    for dependency in dependency_paths(manifest) {
        let source = package.join(dependency);
        let source = fs::canonicalize(&source).map_err(|error| {
            RunnerError::io(format!("failed to resolve {}", source.display()), error)
        })?;
        let relative = source.strip_prefix(root).map_err(|error| {
            RunnerError::Message(format!(
                "path dependency {} is outside the workspace: {error}",
                source.display()
            ))
        })?;
        if !linked.insert(relative.to_path_buf()) {
            continue;
        }
        members.insert(relative.to_string_lossy().into_owned());
        let link = workspace.join(relative);
        if let Some(parent) = link.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                RunnerError::io(format!("failed to create {}", parent.display()), error)
            })?;
        }
        match fs::symlink_metadata(&link) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                fs::remove_file(&link).map_err(|error| {
                    RunnerError::io(format!("failed to remove {}", link.display()), error)
                })?;
            }
            Ok(_) => remove_directory(&link)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(RunnerError::io(
                    format!("failed to inspect {}", link.display()),
                    error,
                ));
            }
        }
        std::os::unix::fs::symlink(&source, &link).map_err(|error| {
            RunnerError::io(
                format!("failed to link {} to {}", link.display(), source.display()),
                error,
            )
        })?;
        let dependency_manifest = source.join("Cargo.toml");
        let dependency_text = fs::read_to_string(&dependency_manifest).map_err(|error| {
            RunnerError::io(
                format!("failed to read {}", dependency_manifest.display()),
                error,
            )
        })?;
        link_dependencies(workspace, root, &source, &dependency_text, members, linked)?;
    }
    Ok(())
}

/// The relative paths in dependency inline tables of `manifest`.
fn dependency_paths(manifest: &str) -> Vec<&Path> {
    manifest
        .lines()
        .filter_map(|line| {
            let (_, rest) = line
                .split_once(" path = \"")
                .filter(|(before, _)| before.contains('{'))?;
            let (path, _) = rest.split_once('"')?;
            let path = Path::new(path);
            (!path.is_absolute()).then_some(path)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use std::path::Path;

    use super::{
        Landed, dependency_paths, inherited_workspace_tables, kept_declarations, profiles_of,
    };

    #[test]
    fn a_workspace_hands_on_its_profiles_alone() {
        let manifest = "[workspace]\nmembers = [\"a\"]\n\n[profile.dev.package.wrapping]\noverflow-checks = false\n\n[workspace.lints]\nrust = 1\n";
        assert_eq!(
            profiles_of(manifest),
            "[profile.dev.package.wrapping]\noverflow-checks = false\n\n"
        );
    }

    #[test]
    fn linked_members_inherit_the_root_workspace_tables() {
        let manifest = "[workspace]\nmembers = [\"a\"]\n\n[workspace.lints.rust]\nunsafe_code = \"deny\"\n\n[profile.dev]\nopt-level = 1\n";
        assert_eq!(
            inherited_workspace_tables(manifest),
            "[workspace.lints.rust]\nunsafe_code = \"deny\"\n\n"
        );
    }

    #[test]
    fn relative_path_dependencies_are_found() {
        let manifest = "[dependencies]\nrydshift = { path = \"../../rydshift\", features = [\"apple\"] }\nfixed = { path = \"/abs\" }\nserde = \"1\"\neither = { package = \"either\", path = \"../either_two\" }\n";
        assert_eq!(
            dependency_paths(manifest),
            [Path::new("../../rydshift"), Path::new("../either_two")]
        );
    }

    #[test]
    fn a_dropped_module_takes_its_attributes_along() {
        let declared = "#![feature(x)]\n#[cfg_attr(rydshift, checked)]\n/// Checked.\npub mod checked;\npub mod plain;\nmod shared;\n";
        assert_eq!(
            kept_declarations(declared, |module| module == "plain"),
            ["#![feature(x)]", "pub mod plain;", "mod shared;"]
        );
        assert_eq!(
            kept_declarations(declared, |_| true),
            [
                "#![feature(x)]",
                "#[cfg_attr(rydshift, checked)]",
                "/// Checked.",
                "pub mod checked;",
                "pub mod plain;",
                "mod shared;"
            ]
        );
    }

    #[test]
    fn a_listed_back_end_is_held_to_what_is_listed() {
        let landed = Landed::Listed(BTreeSet::from([
            "fixtures::numerics".to_owned(),
            "fail::union".to_owned(),
        ]));
        assert!(landed.module("fixtures", "numerics"));
        assert!(!landed.module("fixtures", "strings"));
        assert!(landed.rejection("union"));
        assert!(!landed.layout("no_island"));
        assert!(Landed::All.binary("fixtures", "tool"));
    }
}
