//! One suite's run: compile the package, type-check what it generated, then run its entries
//! and binaries against their native builds.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::arguments::{Config, RunnerError};
use super::binaries::{BinaryReport, list_binaries, run_binary};
use super::compare::EntryRunner;
use super::fixtures::{FixtureCompilation, compile_fixtures};
use super::identity::check_wasm_identity;
use super::pool::run_in_pool;
use super::process::{remove_directory, text};
use super::reports::{ModuleReport, Verdict};
use super::suites::Suite;
use super::typecheck::{TypeCheckReport, type_check};

/// The programs every suite is run with.
pub(super) struct Tools {
    pub(super) root: PathBuf,
    pub(super) rydshift: PathBuf,
    pub(super) fixture_probe: PathBuf,
}

pub(super) struct SuiteReport {
    pub(super) modules: Vec<ModuleReport>,
    pub(super) binaries: Vec<BinaryReport>,
    /// Failures that belong to no one module or binary: a build failure nothing accounts
    /// for, and type errors outside every fixture's files. Any of them fails the suite.
    pub(super) global: Vec<String>,
}

impl SuiteReport {
    pub(super) fn passed(&self, no_run: bool) -> bool {
        self.global.is_empty()
            && self.modules.iter().all(|report| report.passed(no_run))
            && self.binaries.iter().all(|report| report.passed(no_run))
    }
}

/// Where a suite's generated code goes, relative to the workspace root.
fn output_directory(suite: &Suite) -> PathBuf {
    Path::new("target").join(format!("rydshift-{}", suite.package))
}

pub(super) fn run_suite(
    suite: &Suite,
    modules: Vec<String>,
    entries: &BTreeMap<String, Vec<String>>,
    tools: &Tools,
    config: &Config,
) -> Result<SuiteReport, RunnerError> {
    let root = tools.root.as_path();
    let binary_names = if config.is_full() {
        list_binaries(root, suite)?
    } else {
        Vec::new()
    };
    let generated_directory = output_directory(suite);
    let FixtureCompilation {
        modules: mut failures,
        binaries: mut binary_failures,
        unattributed,
    } = compile_fixtures(
        suite,
        &modules,
        &binary_names,
        root,
        &tools.rydshift,
        &root.join(&generated_directory),
        config.verbose,
    )?;
    let mut global: Vec<String> = unattributed
        .iter()
        .map(|failure| {
            format!(
                "the build of `{}` failed with {}{}:\n{}",
                suite.package,
                failure.status,
                if failure.timed_out {
                    " (timed out)"
                } else {
                    ""
                },
                text(&failure.stderr)
            )
        })
        .collect();
    let mut reports: Vec<ModuleReport> = modules
        .into_iter()
        .map(|module| ModuleReport {
            compile_failure: failures.remove(&module),
            name: module,
            type_errors: Vec::new(),
            entries: Vec::new(),
        })
        .collect();
    let mut binary_reports: Vec<BinaryReport> = binary_names
        .into_iter()
        .map(|binary| BinaryReport {
            compile_failure: binary_failures.remove(&binary),
            name: binary,
            type_errors: Vec::new(),
            comparison: None,
        })
        .collect();
    let compiled: Vec<String> = reports
        .iter()
        .filter(|report| report.compile_failure.is_none())
        .map(|report| report.name.clone())
        .collect();
    let compiled_binaries: Vec<String> = binary_reports
        .iter()
        .filter(|report| report.compile_failure.is_none())
        .map(|report| report.name.clone())
        .collect();
    let TypeCheckReport {
        per_module: mut type_errors,
        per_binary: mut binary_type_errors,
        global: global_type_errors,
    } = type_check(
        root,
        &generated_directory,
        &compiled,
        &compiled_binaries,
        config.verbose,
    )?;
    global.extend(global_type_errors);
    for report in &mut reports {
        report.type_errors = type_errors.remove(&report.name).unwrap_or_default();
    }
    for report in &mut binary_reports {
        report.type_errors = binary_type_errors.remove(&report.name).unwrap_or_default();
    }
    if global.is_empty() && !config.no_run {
        run_entries(suite, &mut reports, entries, tools, config)?;
        let names: Vec<(usize, String)> = binary_reports
            .iter()
            .enumerate()
            .filter(|(_, report)| report.type_checked())
            .map(|(index, report)| (index, report.name.clone()))
            .collect();
        let comparisons = run_in_pool(names, config.jobs, |(index, name)| {
            (
                index,
                run_binary(
                    &name,
                    root,
                    &root.join(&generated_directory),
                    config.verbose,
                ),
            )
        })?;
        for (index, comparison) in comparisons {
            if let Some(report) = binary_reports.get_mut(index) {
                report.comparison = Some(comparison?);
            }
        }
    }
    let compiled_everything = reports
        .iter()
        .all(|report| report.compile_failure.is_none())
        && binary_reports
            .iter()
            .all(|report| report.compile_failure.is_none());
    // A suite with no settings of its own has nothing that needs an island, so the opt-in
    // must leave what it generates unchanged.
    let has_settings = root.join(suite.directory).join("rydshift.toml").is_file();
    if !has_settings && config.is_full() && global.is_empty() && compiled_everything {
        global.extend(check_wasm_identity(
            suite,
            root,
            &tools.rydshift,
            &root.join(&generated_directory),
            config.verbose,
        )?);
    }
    Ok(SuiteReport {
        modules: reports,
        binaries: binary_reports,
        global,
    })
}

/// Runs every entry of the modules that compiled and type-checked, several at a time.
fn run_entries(
    suite: &Suite,
    reports: &mut [ModuleReport],
    entries: &BTreeMap<String, Vec<String>>,
    tools: &Tools,
    config: &Config,
) -> Result<(), RunnerError> {
    let root = tools.root.as_path();
    let panic_directory = root.join("target/rydshift-run").join(suite.package);
    remove_directory(&panic_directory)?;
    fs::create_dir_all(&panic_directory).map_err(|error| {
        RunnerError::io(
            format!("failed to create {}", panic_directory.display()),
            error,
        )
    })?;
    let generated_directory = root.join(output_directory(suite));
    let runner = EntryRunner {
        root,
        fixture_probe: &tools.fixture_probe,
        package: suite.package,
        output_directory: &generated_directory,
        panic_directory: &panic_directory,
        verbose: config.verbose,
    };
    let mut jobs = Vec::new();
    for (index, report) in reports.iter().enumerate() {
        if report.compile_failure.is_some() || !report.type_errors.is_empty() {
            continue;
        }
        let names = entries.get(&report.name).ok_or_else(|| {
            RunnerError::Message(format!("missing entry list for `{}`", report.name))
        })?;
        jobs.extend(
            names
                .iter()
                .map(|entry| (index, report.name.clone(), entry.clone())),
        );
    }
    let finished = run_in_pool(jobs, config.jobs, |(index, module, entry)| {
        (index, runner.run(&module, &entry))
    })?;
    for (index, report) in finished {
        if let Some(module) = reports.get_mut(index) {
            module.entries.push(report?);
        }
    }
    Ok(())
}
