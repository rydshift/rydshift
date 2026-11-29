//! Fixture discovery, selection, runtime building, and compilation.

use rydshift_ir::capacity::{STRING_CAPACITY_ENV, StringCapacity};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use super::arguments::{Config, RunnerError};
use super::binaries::list_binaries;
use super::fixture_modules::fixture_modules;
use super::landed::{Targets, landing_package};
use super::process::{
    BUILD_TIMEOUT, BackEnd, ProcessOutput, RUN_TIMEOUT, process_failure, remove_directory,
    require_success, run_command, text,
};
use super::projects::PROJECTS;
use super::published::Variant;
use super::suite::Tools;
use super::suites::{Run, SUITES, Suite};

/// The entries of every fixture module, by package and then by module.
pub(super) type Entries = BTreeMap<String, BTreeMap<String, Vec<String>>>;

pub(super) struct CompileFailure {
    pub(super) status: ExitStatus,
    pub(super) stdout: Vec<u8>,
    pub(super) stderr: Vec<u8>,
    pub(super) timed_out: bool,
}

pub(super) struct FixtureCompilation {
    pub(super) modules: BTreeMap<String, CompileFailure>,
    pub(super) binaries: BTreeMap<String, CompileFailure>,
    /// The build failed and nothing it reported belongs to a module or binary of the suite.
    pub(super) unattributed: Option<CompileFailure>,
}

pub(super) fn list_entries(
    fixture_probe: &Path,
    root: &Path,
    verbose: bool,
) -> Result<Entries, RunnerError> {
    let mut command = Command::new(fixture_probe);
    command.arg("--list");
    let output = run_command(command, root, RUN_TIMEOUT, verbose)?;
    if !output.status.success() || output.timed_out {
        return Err(RunnerError::Message(format!(
            "fixture-probe --list failed\n{}",
            process_failure(&output)
        )));
    }
    let listing = String::from_utf8(output.stdout).map_err(|error| {
        RunnerError::Message(format!(
            "fixture-probe --list returned invalid UTF-8: {error}"
        ))
    })?;
    let mut result = Entries::new();
    for (line_number, line) in (1_usize..).zip(listing.lines()) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [package, module, entry] = fields.as_slice() else {
            return Err(RunnerError::Message(format!(
                "fixture-probe --list line {line_number} is malformed: {line:?}"
            )));
        };
        let entries = result
            .entry((*package).to_owned())
            .or_default()
            .entry((*module).to_owned())
            .or_default();
        if entries.iter().any(|existing| existing == entry) {
            return Err(RunnerError::Message(format!(
                "fixture-probe --list contains duplicate `{package} {module} {entry}`"
            )));
        }
        entries.push((*entry).to_owned());
    }
    if result.is_empty() {
        return Err(RunnerError::Message(
            "fixture-probe --list returned no fixtures".to_owned(),
        ));
    }
    Ok(result)
}

/// The modules of a suite whose entries never run, each with no entries.
pub(super) fn declared_modules(
    root: &Path,
    suite: &Suite,
) -> Result<BTreeMap<String, Vec<String>>, RunnerError> {
    let lib_path = root.join(suite.directory).join("src/lib.rs");
    let source = fs::read_to_string(&lib_path).map_err(|error| {
        RunnerError::Message(format!("cannot read {}: {error}", lib_path.display()))
    })?;
    let modules = fixture_modules(&source, &lib_path)
        .map_err(|error| RunnerError::Message(error.to_string()))?;
    Ok(modules
        .into_iter()
        .map(|module| (module, Vec::new()))
        .collect())
}

/// Whether `modules` and `binaries` are every module and binary of `suite`.
fn holds_whole(
    root: &Path,
    suite: &Suite,
    modules: &[String],
    binaries: &[String],
) -> Result<bool, RunnerError> {
    let declared: Vec<String> = if suite.run == Run::Binaries {
        Vec::new()
    } else {
        declared_modules(root, suite)?.into_keys().collect()
    };
    let held: BTreeSet<&String> = modules.iter().collect();
    Ok(declared.len() == held.len()
        && declared.iter().all(|module| held.contains(module))
        && list_binaries(root, suite)? == binaries)
}

/// The private modules of a suite, which its fixture modules share: `mod name;` of its root.
pub(super) fn shared_modules(root: &Path, suite: &Suite) -> Result<Vec<String>, RunnerError> {
    // A suite of binaries alone has no library to share modules of.
    if suite.run == Run::Binaries {
        return Ok(Vec::new());
    }
    let lib_path = root.join(suite.directory).join("src/lib.rs");
    let source = fs::read_to_string(&lib_path).map_err(|error| {
        RunnerError::Message(format!("cannot read {}: {error}", lib_path.display()))
    })?;
    Ok(source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("mod ")?.strip_suffix(';'))
        .map(str::to_owned)
        .collect())
}

/// Checks that every suite, module and reject fixture named on the command line exists.
pub(super) fn check_requests(
    root: &Path,
    config: &Config,
    entries: &Entries,
) -> Result<(), RunnerError> {
    for package in &config.requested_suites {
        if !SUITES.iter().any(|suite| suite.package == package) {
            return Err(RunnerError::Message(format!("unknown suite `{package}`")));
        }
    }
    for module in &config.requested_modules {
        if !entries.values().any(|modules| modules.contains_key(module)) {
            return Err(RunnerError::Message(format!(
                "unknown fixture module `{module}`"
            )));
        }
    }
    for project in &config.requested_projects {
        if !PROJECTS.iter().any(|known| known.name == project) {
            return Err(RunnerError::Message(format!(
                "unknown project `project/{project}`"
            )));
        }
    }
    let failing = root.join("tooling/fixtures/fail");
    for rejection in &config.requested_rejections {
        if !failing.join(format!("{rejection}.rs")).is_file() && !failing.join(rejection).is_dir() {
            return Err(RunnerError::Message(format!(
                "unknown reject fixture `fail/{rejection}`"
            )));
        }
    }
    Ok(())
}

/// The modules of `suite` this run covers, in order.
pub(super) fn select_modules(config: &Config, suite: &Suite, entries: &Entries) -> Vec<String> {
    let Some(modules) = entries
        .get(suite.package)
        .filter(|_| config.names_suite(suite))
    else {
        return Vec::new();
    };
    modules
        .keys()
        .filter(|module| config.is_full() || config.requested_modules.contains(module))
        .cloned()
        .collect()
}

/// Readies what the back end's output runs on: its runtime, and its own support files. It
/// builds the runtime, optimized, so it has as long as a build.
pub(super) fn prepare(back_end: &BackEnd, root: &Path, verbose: bool) -> Result<(), RunnerError> {
    let command = back_end.conformance("prepare", root);
    let output = run_command(command, root, BUILD_TIMEOUT, verbose)?;
    require_success(&format!("the preparation of `{}`", back_end.name), output)
}

/// What a module or binary the build never reached fails with.
const STOPPED: &[u8] = b"not compiled: the build stopped before this target";

/// How cargo sums up the errors of a crate, which points at no source.
const SUMMARY: &str = "error: could not compile";

/// Why one module or binary of a build did not compile, or `None` when it did: its file is
/// there and no error points into its source.
fn target_failure(
    build: &ProcessOutput,
    generated: &Path,
    source: &Path,
) -> Option<CompileFailure> {
    let errors = errors_in(&build.stderr, &source.to_string_lossy());
    if generated.is_file() && errors.is_empty() {
        return None;
    }
    let stderr = if !errors.is_empty() {
        errors
    } else if build.status.success() && !build.timed_out {
        b"the compiler reported success and wrote no file".to_vec()
    } else {
        STOPPED.to_vec()
    };
    Some(CompileFailure {
        status: build.status,
        stdout: Vec::new(),
        stderr,
        timed_out: build.timed_out,
    })
}

/// Compiles the whole suite once into an emptied output directory, so nothing from an earlier
/// run can stand in for what this one failed to write.
pub(super) fn compile_fixtures(
    suite: &Suite,
    targets: &Targets<'_>,
    tools: &Tools,
    output_directory: &Path,
    variant: &Variant,
    verbose: bool,
) -> Result<FixtureCompilation, RunnerError> {
    remove_directory(output_directory)?;
    let Targets {
        modules, binaries, ..
    } = *targets;
    let package_directory = PathBuf::from(suite.directory);
    // A build of less than the whole suite, the modules a run names or what a back end still
    // landing is held to, is a package of only those: one module it cannot translate leaves the
    // whole crate unwritten. The whole suite builds the suite itself, whose own workspace may
    // say how it is built.
    let manifest = if !holds_whole(&tools.root, suite, modules, binaries)? {
        landing_package(
            &tools.back_end.output(&tools.root, "landing"),
            &tools.root,
            suite,
            targets,
        )?
        .join("Cargo.toml")
    } else {
        package_directory.join("Cargo.toml")
    };
    let mut command = tools.rydshift.command(&tools.back_end, "build");
    command
        .arg("--manifest-path")
        .arg(manifest)
        .arg("--out")
        .arg(output_directory);
    if let Some(registry) = &variant.registry {
        command.env("RYDSHIFT_REGISTRY", registry);
    }
    if let Some(config) = &variant.config {
        command.env("RYDSHIFT_CONFIG", config);
    }
    match variant.string_capacity {
        StringCapacity::Observed => command.env(STRING_CAPACITY_ENV, "observed"),
        StringCapacity::Unobserved => command.env_remove(STRING_CAPACITY_ENV),
    };
    let build = run_command(command, &tools.root, BUILD_TIMEOUT, verbose)?;
    let mut module_failures = BTreeMap::new();
    for module in modules {
        let failure = target_failure(
            &build,
            &tools
                .back_end
                .description
                .layout
                .module_file(output_directory, module),
            &package_directory.join("src").join(format!("{module}.rs")),
        );
        module_failures.extend(failure.map(|failure| (module.clone(), failure)));
    }
    let mut binary_failures = BTreeMap::new();
    for binary in binaries {
        let failure = target_failure(
            &build,
            &tools
                .back_end
                .description
                .layout
                .binary_file(output_directory, binary),
            &package_directory
                .join("src/bin")
                .join(format!("{binary}.rs")),
        );
        binary_failures.extend(failure.map(|failure| (binary.clone(), failure)));
    }
    let failed = !build.status.success() || build.timed_out;
    // What stopped the build where it points into no module or binary the run covers, an error
    // of a module not named, say, is the suite's: else nothing would say why the build stopped.
    let sources: Vec<String> = modules
        .iter()
        .map(|module| package_directory.join("src").join(format!("{module}.rs")))
        .chain(binaries.iter().map(|binary| {
            package_directory
                .join("src/bin")
                .join(format!("{binary}.rs"))
        }))
        .map(|source| source.to_string_lossy().into_owned())
        .collect();
    let elsewhere = errors_where(&build.stderr, |block| {
        !block.starts_with(SUMMARY)
            && !primary_location(block)
                .is_some_and(|location| sources.iter().any(|source| location.contains(source)))
    });
    let explained = module_failures
        .values()
        .chain(binary_failures.values())
        .any(|failure| failure.stderr != STOPPED);
    let unattributed =
        (failed && (!elsewhere.is_empty() || !explained)).then_some(CompileFailure {
            status: build.status,
            stdout: build.stdout,
            stderr: if elsewhere.is_empty() {
                build.stderr
            } else {
                elsewhere
            },
            timed_out: build.timed_out,
        });
    Ok(FixtureCompilation {
        modules: module_failures,
        binaries: binary_failures,
        unattributed,
    })
}

/// The errors in `stderr` that point into `file`, each with its message line.
fn errors_in(stderr: &[u8], file: &str) -> Vec<u8> {
    errors_where(stderr, |block| {
        primary_location(block).is_some_and(|location| location.contains(file))
    })
}

/// Where the error `block` points: its first location. A note the compiler gives apart, as the
/// translation decisions an item sets, follows the error before it in the block and points
/// elsewhere, which is not where the error is.
fn primary_location(block: &str) -> Option<&str> {
    block
        .lines()
        .map(str::trim_start)
        .find_map(|line| line.strip_prefix("--> "))
}

/// The errors in `stderr`, each its message line and what follows it, that `kept` keeps.
fn errors_where(stderr: &[u8], kept: impl Fn(&str) -> bool) -> Vec<u8> {
    let text = text(stderr);
    let mut selected = String::new();
    let mut current = String::new();
    let mut is_error = false;
    for line in text.lines() {
        if line.starts_with("error") || line.starts_with("warning") {
            if is_error && kept(&current) {
                selected.push_str(&current);
            }
            current.clear();
            is_error = line.starts_with("error");
        }
        current.push_str(line);
        current.push('\n');
    }
    if is_error && kept(&current) {
        selected.push_str(&current);
    }
    selected.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::{SUMMARY, errors_in, errors_where, primary_location};

    #[test]
    fn only_errors_that_point_into_the_file_are_selected() {
        let stderr = "\
warning: unused variable
 --> tooling/fixtures/src/strings.rs:4:9
error: rydshift: first
 --> tooling/fixtures/src/strings.rs:7:5
error: rydshift: elsewhere
 --> tooling/fixtures/src/issue_strings.rs:2:1
error: could not compile `fixtures` (lib) due to 2 previous errors
";
        assert_eq!(
            String::from_utf8_lossy(&errors_in(
                stderr.as_bytes(),
                "tooling/fixtures/src/strings.rs"
            )),
            "error: rydshift: first\n --> tooling/fixtures/src/strings.rs:7:5\n"
        );
        assert!(errors_in(stderr.as_bytes(), "tooling/fixtures/src/vec_slices.rs").is_empty());
    }

    #[test]
    fn an_error_is_where_it_points_first_and_not_where_a_note_after_it_points() {
        let stderr = "\
error: rydshift: threads
 --> testground/src/held_standards.rs:7:5
note: translated with integers = \"wrapping\"
 --> testground/src/keys.rs:2:1
error: could not compile `testground` (lib) due to 1 previous error
";
        assert!(errors_in(stderr.as_bytes(), "testground/src/keys.rs").is_empty());
        assert!(!errors_in(stderr.as_bytes(), "testground/src/held_standards.rs").is_empty());
        assert_eq!(
            primary_location("error: rydshift: threads\n --> a.rs:1:1\n --> b.rs:2:2\n"),
            Some("a.rs:1:1")
        );
    }

    #[test]
    fn errors_that_point_into_no_covered_source_are_found_without_the_summary() {
        let stderr = "\
error: rydshift: covered
 --> tooling/fixtures/src/strings.rs:7:5
error: rydshift: a module not named
 --> tooling/fixtures/src/peek_mut.rs:2:1
error: could not compile `fixtures` (lib) due to 2 previous errors
";
        let elsewhere = errors_where(stderr.as_bytes(), |block| {
            !block.starts_with(SUMMARY)
                && !primary_location(block)
                    .is_some_and(|location| location.contains("tooling/fixtures/src/strings.rs"))
        });
        assert_eq!(
            String::from_utf8_lossy(&elsewhere),
            "error: rydshift: a module not named\n --> tooling/fixtures/src/peek_mut.rs:2:1\n"
        );
    }
}
