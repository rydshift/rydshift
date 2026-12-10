//! One suite's run: compile the package, type-check what it generated, then run its entries
//! and binaries against their native builds.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use super::arguments::{Config, RunnerError};
use super::binaries::{BinaryReport, list_binaries, native_binaries, run_binary};
use super::selection::{Coverage, Selected};
use rydshift_ir::plugin::conformance::CheckReport;

use super::capabilities::Status;
use super::check::{Checked, check};
use super::compare::EntryRunner;
use super::fixtures::{FixtureCompilation, compile_fixtures, shared_modules};
use super::held::binary_key;
use super::identity::check_islands_identity;
use super::landed::Targets;
use super::natives::NativeRuns;
use super::pool::run_in_pool;
use super::process::{BackEnd, Compiler, remove_directory, text};
use super::published::Variant;
use super::reached::reached_modules;
use super::reports::{ModuleReport, Verdict};
use rydshift_ir::plugin::conformance::StrategyRun;

use super::expected;
use super::suites::{Run, Suite};

/// The programs every suite is run with.
pub(super) struct Tools {
    pub(super) root: PathBuf,
    pub(super) rydshift: Compiler,
    pub(super) fixture_probe: PathBuf,
    /// What each entry did natively, which every back end and variant of the run compares with.
    pub(super) natives: Arc<NativeRuns>,
    /// The back end checked.
    pub(super) back_end: BackEnd,
}

pub(super) struct SuiteReport {
    pub(super) modules: Vec<ModuleReport>,
    pub(super) binaries: Vec<BinaryReport>,
    /// Failures that belong to no one module or binary: a build failure nothing accounts
    /// for, and type errors outside every fixture's files. Any of them fails the suite.
    pub(super) global: Vec<String>,
    /// Whether its entries and binaries ran, or its output was only checked.
    pub(super) run: StrategyRun,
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
        let no_run = self.ran_nothing(no_run);
        self.global.is_empty()
            && self.modules.iter().all(|report| report.passed(no_run))
            && self.binaries.iter().all(|report| report.passed(no_run))
    }

    /// Whether nothing of the suite ran: the runner was told not to, or its output was only
    /// checked.
    pub(super) fn ran_nothing(&self, no_run: bool) -> bool {
        no_run || self.run == StrategyRun::Check
    }
}

/// The binaries of `suite`, which the back end builds, that it is held to.
pub(super) fn held_binaries(suite: &Suite, tools: &Tools) -> Result<Vec<String>, RunnerError> {
    let mut held = Vec::new();
    for binary in list_binaries(&tools.root, suite)? {
        let key = binary_key(suite.package, &binary);
        if tools.back_end.held.checked(&key, true)? == Status::Held {
            held.push(binary);
        }
    }
    Ok(held)
}

/// What a suite's output is named, among the back end's.
fn output_name(suite: &Suite, variant: &Variant) -> String {
    match &variant.suffix {
        Some(suffix) => format!("{}-{suffix}", suite.package),
        None => suite.package.to_owned(),
    }
}

/// Where a suite's generated code goes.
fn output_directory(suite: &Suite, variant: &Variant, tools: &Tools) -> PathBuf {
    tools
        .back_end
        .output(&tools.root, &output_name(suite, variant))
}

pub(super) fn run_suite(
    suite: &Suite,
    selected: Selected,
    entries: &BTreeMap<String, Vec<String>>,
    tools: &Tools,
    config: &Config,
    variant: &Variant,
) -> Result<SuiteReport, RunnerError> {
    let root = tools.root.as_path();
    let Selected {
        modules,
        binaries: binary_names,
        coverage,
        ..
    } = selected;
    let generated_directory = output_directory(suite, variant, tools);
    // A module another reaches through `crate::`, or a binary through the library's paths, is
    // built and checked beside it, as one they share is, whether or not the run covers it.
    let reached = reached_modules(root, suite, &modules, &binary_names)?;
    let FixtureCompilation {
        modules: mut failures,
        binaries: mut binary_failures,
        unattributed,
    } = compile_fixtures(
        suite,
        &Targets {
            modules: &modules,
            reached: &reached,
            binaries: &binary_names,
        },
        tools,
        &generated_directory,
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
    let CheckReport {
        per_module: mut type_errors,
        per_binary: mut binary_type_errors,
        global: global_type_errors,
    } = check(
        &tools.back_end,
        root,
        &generated_directory,
        &Checked {
            krate: suite.package,
            modules: &compiled,
            shared: &shared_modules(root, suite)?
                .into_iter()
                .chain(reached.iter().cloned())
                .collect::<Vec<_>>(),
            entries,
            binaries: &compiled_binaries,
        },
        variant,
        config.verbose,
    )?;
    global.extend(global_type_errors);
    for report in &mut reports {
        report.type_errors = type_errors.remove(&report.name).unwrap_or_default();
    }
    for report in &mut binary_reports {
        report.type_errors = binary_type_errors.remove(&report.name).unwrap_or_default();
    }
    if global.is_empty() && !config.no_run && variant.run == StrategyRun::Run {
        match suite.run {
            Run::Compared | Run::Expected => {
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
        && tools.back_end.description.identity
        && suite.run == Run::Compared
        && coverage == Coverage::Whole
        && global.is_empty()
        && compiled_everything
    {
        global.extend(check_islands_identity(
            suite,
            tools,
            &generated_directory,
            config.verbose,
        )?);
    }
    Ok(SuiteReport {
        modules: reports,
        binaries: binary_reports,
        global,
        run: variant.run,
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
    let native = native_binaries(root, suite, &tools.natives, config.verbose)?;
    let generated_directory = output_directory(suite, variant, tools);
    let conformance_arguments = variant.conformance_arguments();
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
                &generated_directory,
                &conformance_arguments,
                tools,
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
    let conformance_arguments = variant.conformance_arguments();
    let panic_directory = tools
        .back_end
        .output(root, "run")
        .join(output_name(suite, variant));
    remove_directory(&panic_directory)?;
    fs::create_dir_all(&panic_directory).map_err(|error| {
        RunnerError::io(
            format!("failed to create {}", panic_directory.display()),
            error,
        )
    })?;
    let generated_directory = output_directory(suite, variant, tools);
    let expected = (suite.run == Run::Expected).then(|| expected::directory(root, suite));
    let runner = EntryRunner {
        root,
        fixture_probe: &tools.fixture_probe,
        natives: &tools.natives,
        back_end: &tools.back_end,
        package: suite.package,
        output_directory: &generated_directory,
        panic_directory: &panic_directory,
        conformance_arguments: &conformance_arguments,
        expected: expected.as_deref(),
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
