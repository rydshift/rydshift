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
/// manifest, and a `lib.rs` that declares only `modules`, whose sources, and those of
/// `binaries`, are the suite's own through links. It is a member of a workspace of its own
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
    write(
        &workspace.join("Cargo.toml"),
        &format!(
            "[workspace]\nmembers = [{:?}]\nresolver = \"3\"\n",
            suite.directory
        ),
    )?;
    let manifest = original.join("Cargo.toml");
    write(
        &package.join("Cargo.toml"),
        &fs::read_to_string(&manifest).map_err(|error| {
            RunnerError::io(format!("failed to read {}", manifest.display()), error)
        })?,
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
    let mut linked: Vec<(PathBuf, PathBuf)> = Vec::new();
    for module in modules {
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::Landed;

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
