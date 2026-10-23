//! One suite's run: compile the package, type-check what it generated, then run its entries
//! and binaries against their native builds.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::arguments::{Config, RunnerError};
use super::binaries::{BinaryReport, list_binaries, native_binaries, run_binary};
use super::compare::EntryRunner;
use super::fixtures::{FixtureCompilation, compile_fixtures};
use super::identity::check_wasm_identity;
use super::pool::run_in_pool;
use super::process::{remove_directory, text};
use super::published::Variant;
use super::reports::{ModuleReport, Verdict};
use super::suites::{Run, Suite};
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
    /// Names each module and binary of the report for the variant of the suite it ran in.
    pub(super) fn name_for(&mut self, variant: &str) {
        for module in &mut self.modules {
            module.name = format!("{} ({variant})", module.name);
        }
        for binary in &mut self.binaries {
            binary.name = format!("{} ({variant})", binary.name);
        }
    }

    pub(super) fn passed(&self, no_run: bool) -> bool {
        self.global.is_empty()
            && self.modules.iter().all(|report| report.passed(no_run))
            && self.binaries.iter().all(|report| report.passed(no_run))
    }
}

/// What a suite's output is named, in `target/`.
fn output_name(suite: &Suite, variant: &Variant) -> String {
    match variant.suffix {
        Some(suffix) => format!("rydshift-{}-{suffix}", suite.package),
        None => format!("rydshift-{}", suite.package),
    }
}

/// Where a suite's generated code goes, relative to the workspace root.
fn output_directory(suite: &Suite, variant: &Variant) -> PathBuf {
    Path::new("target").join(output_name(suite, variant))
}

pub(super) fn run_suite(
    suite: &Suite,
    modules: Vec<String>,
    entries: &BTreeMap<String, Vec<String>>,
    tools: &Tools,
    config: &Config,
    variant: &Variant,
) -> Result<SuiteReport, RunnerError> {
    let root = tools.root.as_path();
    let binary_names = if config.is_full() {
        list_binaries(root, suite)?
    } else {
        Vec::new()
    };
    let generated_directory = output_directory(suite, variant);
    let FixtureCompilation {
        modules: mut failures,
        binaries: mut binary_failures,
        unattributed,
    } = compile_fixtures(
        suite,
        &modules,
        &binary_names,
        tools,
        &root.join(&generated_directory),
        variant,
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
        &variant.resolutions,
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
        match suite.run {
            Run::Compared => {
                run_entries(suite, &mut reports, entries, tools, config, variant)?;
                run_binaries(suite, &mut binary_reports, tools, config, variant)?;
            }
            Run::Binaries => run_binaries(suite, &mut binary_reports, tools, config, variant)?,
            Run::Never => {}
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
    let plain = variant.suffix.is_none();
    if plain
        && !has_settings
        && suite.run == Run::Compared
        && config.is_full()
        && global.is_empty()
        && compiled_everything
    {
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

/// Runs every binary that type-checked against its native build, several at a time.
fn run_binaries(
    suite: &Suite,
    reports: &mut [BinaryReport],
    tools: &Tools,
    config: &Config,
    variant: &Variant,
) -> Result<(), RunnerError> {
    let root = tools.root.as_path();
    let native = native_binaries(root, suite, config.verbose)?;
    let generated_directory = root.join(output_directory(suite, variant));
    let deno_arguments = variant.deno_arguments();
    let names: Vec<(usize, String)> = reports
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
                &native,
                root,
                &generated_directory,
                &deno_arguments,
                config.verbose,
            ),
        )
    })?;
    for (index, comparison) in comparisons {
        if let Some(report) = reports.get_mut(index) {
            report.comparison = Some(comparison?);
        }
    }
    Ok(())
}

/// Runs every entry of the modules that compiled and type-checked, several at a time.
fn run_entries(
    suite: &Suite,
    reports: &mut [ModuleReport],
    entries: &BTreeMap<String, Vec<String>>,
    tools: &Tools,
    config: &Config,
    variant: &Variant,
) -> Result<(), RunnerError> {
    let root = tools.root.as_path();
    let deno_arguments = variant.deno_arguments();
    let panic_directory = root
        .join("target/rydshift-run")
        .join(output_name(suite, variant));
    remove_directory(&panic_directory)?;
    fs::create_dir_all(&panic_directory).map_err(|error| {
        RunnerError::io(
            format!("failed to create {}", panic_directory.display()),
            error,
        )
    })?;
    let generated_directory = root.join(output_directory(suite, variant));
    let runner = EntryRunner {
        root,
        fixture_probe: &tools.fixture_probe,
        package: suite.package,
        output_directory: &generated_directory,
        panic_directory: &panic_directory,
        deno_arguments: &deno_arguments,
        names: variant.names,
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
