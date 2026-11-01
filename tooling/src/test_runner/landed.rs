//! What a back end that is still landing is held to: `fixtures/landed/<back end>.txt` lists it,
//! one per line, as `<package>::<module>`, `<package>::bin::<binary>`,
//! `<package>::published`, `fail::<fixture>` and `crates::<crate>`. A back end with no such file
//! is held to everything.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::arguments::RunnerError;
use super::process::remove_directory;
use super::suites::Suite;

pub(super) enum Landed {
    All,
    Listed(BTreeSet<String>),
}

impl Landed {
    /// What the back end `name` is held to.
    pub(super) fn of(root: &Path, name: &str) -> Result<Landed, RunnerError> {
        let path = root.join("fixtures/landed").join(format!("{name}.txt"));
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

    /// Whether the back end is held to only what is listed.
    pub(super) fn is_listed(&self) -> bool {
        match self {
            Landed::All => false,
            Landed::Listed(_) => true,
        }
    }

    /// Whether any binary of `package` is held.
    pub(super) fn any_binary(&self, package: &str) -> bool {
        match self {
            Landed::All => true,
            Landed::Listed(names) => {
                let prefix = format!("{package}::bin::");
                names.iter().any(|name| name.starts_with(&prefix))
            }
        }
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

/// The package a back end held to only some of `suite` builds in its place: the suite's own
/// manifest, and a `lib.rs` that declares only `modules` and the private modules they share,
/// whose sources, and those of `binaries`, are the suite's own through links. It is a member of a workspace of its own
/// at the suite's path, so what a module writes of its file names it as the suite's does.
pub(super) fn landing_package(
    workspace: &Path,
    root: &Path,
    suite: &Suite,
    modules: &[String],
    binaries: &[String],
) -> Result<PathBuf, RunnerError> {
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
    write(
        &workspace.join("Cargo.toml"),
        &format!(
            "[workspace]\nmembers = [{:?}]\nresolver = \"3\"\n{}",
            suite.directory,
            profiles_of(&root_text)
        ),
    )?;
    let manifest = original.join("Cargo.toml");
    let text = fs::read_to_string(&manifest).map_err(|error| {
        RunnerError::io(format!("failed to read {}", manifest.display()), error)
    })?;
    write(
        &package.join("Cargo.toml"),
        &dependencies_from(&text, &original),
    )?;
    let library = original.join("src/lib.rs");
    let declared = fs::read_to_string(&library)
        .map_err(|error| RunnerError::io(format!("failed to read {}", library.display()), error))?;
    let kept: Vec<&str> = declared
        .lines()
        .filter(|line| {
            line.trim()
                .strip_prefix("pub mod ")
                .and_then(|rest| rest.strip_suffix(';'))
                .is_none_or(|module| modules.iter().any(|kept| kept == module))
        })
        .collect();
    write(&source.join("lib.rs"), &(kept.join("\n") + "\n"))?;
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
    for module in modules.iter().map(String::as_str).chain(shared) {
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

/// `manifest` with each dependency at a path named from `original`, where the package is, so a
/// copy elsewhere depends on the same packages. Each is a member of its own workspace there.
fn dependencies_from(manifest: &str, original: &Path) -> String {
    manifest
        .lines()
        .map(|line| {
            // The path of an inline table, wherever among its keys it is.
            let Some((before, rest)) = line
                .split_once(" path = \"")
                .filter(|(before, _)| before.contains('{'))
            else {
                return line.to_owned();
            };
            let Some((path, after)) = rest.split_once('"') else {
                return line.to_owned();
            };
            if Path::new(path).is_absolute() {
                return line.to_owned();
            }
            format!(
                "{before} path = \"{}\"{after}",
                original.join(path).display()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use std::path::Path;

    use super::{Landed, dependencies_from, profiles_of};

    #[test]
    fn a_workspace_hands_on_its_profiles_alone() {
        let manifest = "[workspace]\nmembers = [\"a\"]\n\n[profile.dev.package.wrapping]\noverflow-checks = false\n\n[workspace.lints]\nrust = 1\n";
        assert_eq!(
            profiles_of(manifest),
            "[profile.dev.package.wrapping]\noverflow-checks = false\n\n"
        );
    }

    #[test]
    fn a_dependency_at_a_path_is_named_from_where_the_package_is() {
        let manifest = "[dependencies]\nrydshift = { path = \"../../rydshift\", features = [\"apple\"] }\nfixed = { path = \"/abs\" }\nserde = \"1\"\neither = { package = \"either\", path = \"../either_two\" }\n";
        assert_eq!(
            dependencies_from(manifest, Path::new("/root/fixtures/apple")),
            "[dependencies]\nrydshift = { path = \"/root/fixtures/apple/../../rydshift\", features = [\"apple\"] }\nfixed = { path = \"/abs\" }\nserde = \"1\"\neither = { package = \"either\", path = \"/root/fixtures/apple/../either_two\" }\n"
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
