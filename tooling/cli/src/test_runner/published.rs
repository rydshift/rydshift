//! A suite built a second time with some of its dependencies published: `rydshift package`
//! packages each, a registry names them, and the suite's code imports them from the packages,
//! which must behave as their translation in the build does. How the output finds a package is
//! the back end's: the runner tells it where each was packaged.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use rydshift_ir::capacity::StringCapacity;
use rydshift_ir::plugin::conformance::StrategyRun;

use super::arguments::RunnerError;
use super::process::{
    BUILD_TIMEOUT, BackEnd, Compiler, process_failure, remove_directory, run_command,
};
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
    directory: "tooling/fixtures/dependency_base",
    name: "@fixtures/dependency-base",
};

/// A crate whose types, traits and callables hold references as values, which a program that reads
/// where one lies generates from its source.
const DEPENDENCY_LENT: Published = Published {
    package: "fixtures_dependency_lent",
    directory: "tooling/fixtures/dependency_lent",
    name: "@fixtures/dependency-lent",
};

/// A crate with island functions, which the island of what uses it holds.
const ISLANDS_COUNTED: Published = Published {
    package: "fixtures_islands_counted_dependency",
    directory: "tooling/fixtures/islands_counted_dependency",
    name: "@fixtures/islands-counted",
};

/// The dependencies of each suite that it is built against a second time, published.
const PUBLISHED: &[(&str, &[Published])] = &[
    ("testground_dependent", &[DEPENDENCY_BASE]),
    ("fixtures_dependent", &[DEPENDENCY_BASE, DEPENDENCY_LENT]),
    ("testground_islands_released", &[ISLANDS_COUNTED]),
    ("fixtures_islands_released", &[ISLANDS_COUNTED]),
];

/// How a reject package of `tooling/fixtures/fail/` is compiled, when it is not built as it is.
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
pub(super) struct Variant {
    /// What the suite's output is named for besides its package, when it is not the plain build.
    pub(super) suffix: Option<String>,
    /// The registry the build reads, in place of the one rydshift is built with.
    pub(super) registry: Option<PathBuf>,
    /// The settings the build reads, in place of the package's `rydshift.toml`.
    pub(super) config: Option<PathBuf>,
    /// Each published package the output imports: what it is imported by, and where it was
    /// packaged.
    pub(super) packages: Vec<(String, PathBuf)>,
    /// What the back end checks and runs the output with, its own options.
    pub(super) options: Vec<String>,
    /// Whether its entries and binaries run, or its output is only checked.
    pub(super) run: StrategyRun,
    /// What the build decides of strings' capacity, where the variant decides it.
    pub(super) string_capacity: StringCapacity,
}

impl Variant {
    /// What the back end's conformance commands are told of the variant.
    pub(super) fn conformance_arguments(&self) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = Vec::new();
        for (specifier, directory) in &self.packages {
            arguments.push("--package".into());
            let mut written = OsString::from(format!("{specifier}="));
            written.push(directory);
            arguments.push(written);
        }
        for option in &self.options {
            arguments.push("--option".into());
            arguments.push(option.into());
        }
        arguments
    }

    /// The build of a suite as it is.
    pub(super) fn plain() -> Variant {
        Variant {
            suffix: None,
            registry: None,
            config: None,
            packages: Vec::new(),
            options: Vec::new(),
            run: StrategyRun::Run,
            string_capacity: StringCapacity::Unobserved,
        }
    }
}

/// Packages the dependencies `suite` names as published, and the variant that builds the suite
/// against them; what failed, when packaging one did.
pub(super) fn publish_suite(
    suite: &Suite,
    root: &Path,
    rydshift: &Compiler,
    back_end: &BackEnd,
    verbose: bool,
) -> Result<Result<Variant, String>, RunnerError> {
    publish(
        suite.package,
        published_of(suite),
        root,
        rydshift,
        back_end,
        verbose,
    )
}

/// Packages each of `packages` for what is named `name`, and the variant that builds it against
/// them; what failed, when packaging one did.
pub(super) fn publish(
    name: &str,
    packages: &[Published],
    root: &Path,
    rydshift: &Compiler,
    back_end: &BackEnd,
    verbose: bool,
) -> Result<Result<Variant, String>, RunnerError> {
    let directory = back_end.output(root, "published").join(name);
    remove_directory(&directory)?;
    let mut registry = String::new();
    let mut packaged = Vec::new();
    for published in packages {
        let out = directory.join(published.package);
        let mut command = rydshift.command(back_end, "package");
        command
            .arg("--manifest-path")
            .arg(Path::new(published.directory).join("Cargo.toml"))
            .args(["--name", published.name, "--specifier", published.name])
            .arg("--out")
            .arg(&out);
        let output = run_command(command, root, BUILD_TIMEOUT, verbose)?;
        if !output.status.success() || output.timed_out {
            return Ok(Err(format!(
                "packaging `{}` failed\n{}",
                published.package,
                process_failure(&output)
            )));
        }
        registry.push_str(&read(&out.join("registry.toml"))?);
        packaged.push((published.name.to_owned(), out));
    }
    let registry_path = directory.join("registry.toml");
    write(&registry_path, &registry)?;
    Ok(Ok(Variant {
        suffix: Some("published".to_owned()),
        registry: Some(registry_path),
        config: None,
        packages: packaged,
        options: Vec::new(),
        run: StrategyRun::Run,
        string_capacity: StringCapacity::Unobserved,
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
