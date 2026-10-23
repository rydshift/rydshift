//! A suite built a second time with some of its dependencies published: `rydshift package`
//! packages each, a registry names them, and the suite's code imports them from the packages,
//! which must behave as their translation in the build does.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use super::arguments::RunnerError;
use super::process::{BUILD_TIMEOUT, process_failure, remove_directory, run_command};
use super::suites::Suite;

/// A dependency packaged with `rydshift package`, which the registry a build reads names.
pub(super) struct Published {
    package: &'static str,
    directory: &'static str,
    /// What the package is named, and what the code that uses it imports it by.
    name: &'static str,
}

/// The crate the dependent fixtures reach into, one item of which cannot be translated.
const DEPENDENCY_BASE: Published = Published {
    package: "fixtures_dependency_base",
    directory: "fixtures/dependency_base",
    name: "@fixtures/dependency-base",
};

/// The dependencies of each suite that it is built against a second time, published.
const PUBLISHED: &[(&str, &[Published])] = &[("fixtures_dependent", &[DEPENDENCY_BASE])];

/// How a reject package of `fixtures/fail/` is compiled, when it is not built as it is.
pub(super) enum Rejected {
    /// Built against these of its dependencies published.
    Against(&'static [Published]),
    /// Packaged with `rydshift package` as this name.
    Packaged(&'static str),
}

const REJECTED: &[(&str, Rejected)] = &[
    ("published_absent", Rejected::Against(&[DEPENDENCY_BASE])),
    (
        "package_unpublished",
        Rejected::Packaged("@fixtures/package-unpublished"),
    ),
    (
        "package_island",
        Rejected::Packaged("@fixtures/package-island"),
    ),
];

/// How the reject package named `name` is compiled, when it is not built as it is.
pub(super) fn rejected(name: &str) -> Option<&'static Rejected> {
    REJECTED
        .iter()
        .find(|(rejected, _)| *rejected == name)
        .map(|(_, how)| how)
}

/// The dependencies `suite` is built against a second time, published.
fn published_of(suite: &Suite) -> &'static [Published] {
    PUBLISHED
        .iter()
        .find(|(package, _)| *package == suite.package)
        .map_or(&[], |(_, published)| *published)
}

/// Whether `suite` is built a second time against published dependencies.
pub(super) fn has_published(suite: &Suite) -> bool {
    !published_of(suite).is_empty()
}

/// How a suite is built and run.
/// How the generated code names what Rust names, which the runner calls an entry by.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ExportNames {
    /// A value in camel case, as `naming = "camel"` writes it.
    Camel,
    /// As Rust writes it, under `naming = "preserve"`.
    Rust,
}

pub(super) struct Variant {
    /// What the suite's output is named for besides its package, when it is not the plain build.
    pub(super) suffix: Option<&'static str>,
    /// The registry the build reads, in place of the one rydshift is built with.
    pub(super) registry: Option<PathBuf>,
    /// The file each specifier a published package is imported by names.
    pub(super) resolutions: BTreeMap<String, PathBuf>,
    /// The import map the generated code runs with, which names those files.
    pub(super) import_map: Option<PathBuf>,
    /// The settings the build reads, in place of the package's `rydshift.toml`.
    pub(super) config: Option<PathBuf>,
    /// Whether the generated code names its modules by other than their `.ts` files, which
    /// Deno resolves only with sloppy imports.
    pub(super) sloppy_imports: bool,
    pub(super) names: ExportNames,
}

impl Variant {
    /// What Deno runs the generated code with, beside `-A`.
    pub(super) fn deno_arguments(&self) -> Vec<std::ffi::OsString> {
        let mut arguments = Vec::new();
        if let Some(import_map) = &self.import_map {
            arguments.push("--import-map".into());
            arguments.push(import_map.clone().into_os_string());
        }
        if self.sloppy_imports {
            arguments.push("--sloppy-imports".into());
        }
        arguments
    }

    /// The build of a suite as it is.
    pub(super) fn plain() -> Variant {
        Variant {
            suffix: None,
            registry: None,
            resolutions: BTreeMap::new(),
            import_map: None,
            config: None,
            sloppy_imports: false,
            names: ExportNames::Camel,
        }
    }
}

/// `jsr.json`, of which the runner reads what the package exports.
#[derive(Deserialize)]
struct JsrManifest {
    exports: BTreeMap<String, String>,
}

/// Packages the dependencies `suite` names as published, and the variant that builds the suite
/// against them; what failed, when packaging one did.
pub(super) fn publish_suite(
    suite: &Suite,
    root: &Path,
    rydshift: &Path,
    verbose: bool,
) -> Result<Result<Variant, String>, RunnerError> {
    publish(suite.package, published_of(suite), root, rydshift, verbose)
}

/// Packages each of `packages` for what is named `name`, and the variant that builds it against
/// them; what failed, when packaging one did.
pub(super) fn publish(
    name: &str,
    packages: &[Published],
    root: &Path,
    rydshift: &Path,
    verbose: bool,
) -> Result<Result<Variant, String>, RunnerError> {
    let directory = root.join("target/rydshift-published").join(name);
    remove_directory(&directory)?;
    let mut registry = String::new();
    let mut resolutions = BTreeMap::new();
    for published in packages {
        let out = directory.join(published.package);
        let mut command = Command::new(rydshift);
        command
            .arg("package")
            .arg("--manifest-path")
            .arg(Path::new(published.directory).join("Cargo.toml"))
            .args(["--name", published.name, "--specifier", published.name])
            .arg("--out")
            .arg(&out);
        let packaged = run_command(command, root, BUILD_TIMEOUT, verbose)?;
        if !packaged.status.success() || packaged.timed_out {
            return Ok(Err(format!(
                "packaging `{}` failed\n{}",
                published.package,
                process_failure(&packaged)
            )));
        }
        registry.push_str(&read(&out.join("registry.toml"))?);
        let manifest: JsrManifest =
            serde_json::from_str(&read(&out.join("jsr.json"))?).map_err(|error| {
                RunnerError::Message(format!("{}: {error}", out.join("jsr.json").display()))
            })?;
        for (export, file) in manifest.exports {
            let specifier = match export.strip_prefix("./") {
                Some(path) => format!("{}/{path}", published.name),
                None => published.name.to_owned(),
            };
            resolutions.insert(specifier, out.join(file.trim_start_matches("./")));
        }
    }
    let registry_path = directory.join("registry.toml");
    write(&registry_path, &registry)?;
    let imports: BTreeMap<&str, String> = resolutions
        .iter()
        .map(|(specifier, file)| (specifier.as_str(), file.display().to_string()))
        .collect();
    let import_map = directory.join("import-map.json");
    let map = serde_json::json!({ "imports": imports });
    write(&import_map, &map.to_string())?;
    Ok(Ok(Variant {
        suffix: Some("published"),
        registry: Some(registry_path),
        resolutions,
        import_map: Some(import_map),
        config: None,
        sloppy_imports: false,
        names: ExportNames::Camel,
    }))
}

fn read(path: &Path) -> Result<String, RunnerError> {
    fs::read_to_string(path)
        .map_err(|error| RunnerError::io(format!("failed to read {}", path.display()), error))
}

fn write(path: &Path, text: &str) -> Result<(), RunnerError> {
    fs::write(path, text)
        .map_err(|error| RunnerError::io(format!("failed to write {}", path.display()), error))
}
