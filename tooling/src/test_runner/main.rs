//! Test runner orchestration and command-line entry point.

mod arguments;
mod binaries;
mod check;
mod compare;
mod expected;
#[path = "../fixture_modules.rs"]
mod fixture_modules;
mod fixtures;
mod generated;
mod identity;
mod landed;
mod layouts;
mod pool;
mod process;
mod published;
mod reached;
mod record;
mod rejections;
mod reports;
mod selection;
mod strategies;
mod suite;
#[path = "../suites.rs"]
mod suites;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use rydshift_ir::plugin::conformance::StrategyRun;

use arguments::{Arguments, Config, RunnerError, USAGE, parse_arguments};
use fixtures::{Entries, check_requests, declared_modules, list_entries, prepare, select_modules};
use layouts::check_layouts;
use process::{BackEnd, Compiler, required_binary, workspace_root};
use published::Variant;
use record::{Part, Record};
use rejections::check_rejections;
use reports::{Verdict, print_reports};
use selection::{Coverage, Scope, Selected};
use suite::{SuiteReport, Tools, landed_binaries, run_suite};
use suites::Suite;
use suites::{Run, SUITES};

fn run(config: Config) -> Result<bool, RunnerError> {
    let started = Instant::now();
    let root = workspace_root()?;
    let rydshift = Compiler::of(&root)?;
    let fixture_probe = required_binary(&root, "fixture-probe")?;
    let mut entries = list_entries(&fixture_probe, &root, config.verbose)?;
    // The probe lists what it runs; a suite that never runs has its modules and no entries,
    // and one of binaries alone has neither.
    for suite in SUITES {
        match suite.run {
            Run::Compared => {}
            Run::Never => {
                entries.insert(suite.package.to_string(), declared_modules(&root, suite)?);
            }
            Run::Binaries => {
                entries.insert(suite.package.to_string(), BTreeMap::new());
            }
            Run::Expected => {
                entries.insert(suite.package.to_string(), expected::entries(&root, suite)?);
            }
        }
    }
    check_requests(&root, &config, &entries)?;
    let mut passed = true;
    for name in config.back_ends() {
        let back_end = BackEnd::of(&root, &name, config.verbose)?;
        prepare(&back_end, &root, config.verbose)?;
        let tools = Tools {
            root: root.clone(),
            rydshift: rydshift.clone(),
            fixture_probe: fixture_probe.clone(),
            back_end,
        };
        passed &= run_back_end(&tools, &config, &entries)?;
    }
    println!(
        "Ran in {:.1}s with {} jobs",
        started.elapsed().as_secs_f64(),
        config.jobs
    );
    Ok(passed)
}
/// Runs every suite with the back end of `tools`, reports what each did, and records what failed.
/// Says why a module the command line names is not run: an error where the back end is named
/// too, and a note where the run covers every back end, which may hold each to other modules.
fn report_unrun(config: &Config, tools: &Tools, reason: String) -> Result<(), RunnerError> {
    let name = &tools.back_end.name;
    if config.back_ends.contains(name) {
        return Err(RunnerError::Message(reason));
    }
    println!("{reason}: not run by `{name}`");
    Ok(())
}

fn run_back_end(tools: &Tools, config: &Config, entries: &Entries) -> Result<bool, RunnerError> {
    let path = Record::path(&tools.root, &tools.back_end.name);
    let previous = Record::load(&path)?;
    let scope = match (&previous, config.failed) {
        (Some(record), true) => Scope::Failed(record),
        (None, true) => {
            return Err(RunnerError::Message(format!(
                "no record of a run of `{}` at {}: run without --failed first",
                tools.back_end.name,
                path.display()
            )));
        }
        (Some(_) | None, false) => Scope::Named,
    };
    let mut ran = Ran::default();
    for suite in SUITES {
        // A suite of a platform's bindings is built only by a back end that reaches it, one of a
        // back end's own decisions only by a back end that declares them, and one of needs only
        // by a back end that expresses them.
        let built = suite
            .platform
            .is_none_or(|platform| tools.back_end.description.reaches.contains(&platform))
            && suite
                .decides
                .iter()
                .all(|key| tools.back_end.description.decisions.contains(*key))
            && suite
                .needs
                .iter()
                .all(|need| tools.back_end.description.expresses.contains(need));
        let (modules, unrun): (Vec<String>, Vec<String>) = select_modules(config, suite, entries)
            .into_iter()
            .partition(|module| built && tools.back_end.landed.module(suite.package, module));
        // A module the command line names is run, or the run says why it is not.
        if !config.is_full() {
            for module in &unrun {
                let reason = if built {
                    format!(
                        "`{module}` is not listed in fixtures/landed/{}.txt",
                        tools.back_end.name
                    )
                } else {
                    format!(
                        "`{module}` is of `{}`, a suite `{}` does not build",
                        suite.package, tools.back_end.name
                    )
                };
                report_unrun(config, tools, reason)?;
            }
        }
        if !built {
            continue;
        }
        let Some(suite_entries) = entries.get(suite.package) else {
            continue;
        };
        let binaries = if config.names_suite(suite.package) {
            landed_binaries(suite, tools)?
        } else {
            Vec::new()
        };
        let plain = Part::plain(suite.package);
        let selected = scope.plain(config, &plain, modules.clone(), binaries.clone());
        if runs(suite, &scope, &selected) {
            let started = Instant::now();
            let report = run_suite(
                suite,
                selected.clone(),
                suite_entries,
                tools,
                config,
                &Variant::plain(),
            )?;
            ran.take(&plain, &selected, report, config.no_run, started.elapsed());
        }
        if published::has_published(suite) && tools.back_end.landed.published(suite.package) {
            let part = Part::variant(suite.package, "published");
            if let Some(selected) = scope.variant(config, &part, modules.clone(), binaries.clone())
                && runs(suite, &scope, &selected)
            {
                let started = Instant::now();
                let report = run_published(suite, selected.clone(), suite_entries, tools, config)?;
                ran.take(&part, &selected, report, config.no_run, started.elapsed());
            }
        }
        for strategy in strategies::strategies_of(&tools.back_end, suite) {
            let part = Part::variant(suite.package, &strategy.suffix);
            let Some(selected) = scope.variant(config, &part, modules.clone(), binaries.clone())
            else {
                continue;
            };
            if !runs(suite, &scope, &selected) {
                continue;
            }
            let started = Instant::now();
            let variant = strategies::variant(strategy, &tools.back_end, &tools.root)?;
            let mut report = run_suite(
                suite,
                selected.clone(),
                suite_entries,
                tools,
                config,
                &variant,
            )?;
            report.name_for(&strategy.suffix);
            ran.take(&part, &selected, report, config.no_run, started.elapsed());
        }
    }
    let recorded = previous
        .as_ref()
        .map(|record| (&record.rejections, &record.layouts));
    // A reject fixture the command line names is checked, or the run says why it is not.
    for rejection in &config.requested_rejections {
        if !tools.back_end.landed.rejection(rejection) {
            report_unrun(
                config,
                tools,
                format!(
                    "`fail/{rejection}` is not listed in fixtures/landed/{}.txt",
                    tools.back_end.name
                ),
            )?;
        }
    }
    let rejections = match scope.rejections(config) {
        Some(checks) => {
            if let Some((recorded, _)) = recorded {
                ran.covered
                    .rejections
                    .extend(checks.covered(recorded).cloned());
            }
            check_rejections(
                &tools.root,
                &tools.rydshift,
                &tools.back_end,
                config,
                &checks,
            )?
        }
        None => Vec::new(),
    };
    let layouts = match scope.layouts(config) {
        Some(checks) => {
            if let Some((_, recorded)) = recorded {
                ran.covered
                    .layouts
                    .extend(checks.covered(recorded).cloned());
            }
            check_layouts(
                &tools.root,
                &tools.rydshift,
                &tools.back_end,
                config,
                &checks,
            )?
        }
        None => Vec::new(),
    };
    for rejection in &rejections {
        ran.covered.rejections.insert(rejection.name.clone());
        if rejection.problem.is_some() {
            ran.failed.rejections.insert(rejection.name.clone());
        }
    }
    for layout in &layouts {
        ran.covered.layouts.insert(layout.name.clone());
        if layout.problem.is_some() {
            ran.failed.layouts.insert(layout.name.clone());
        }
    }
    print_reports(&tools.back_end, &ran.reports, &rejections, &layouts, config);
    ran.print_slowest();
    let all_passed = ran
        .reports
        .iter()
        .all(|report| report.passed(config.no_run))
        && rejections
            .iter()
            .all(|rejection| rejection.problem.is_none())
        && layouts.iter().all(|layout| layout.problem.is_none());
    let Ran {
        covered,
        failed,
        passed,
        ..
    } = ran;
    generated::take_in(
        &generated::path(&tools.root, &tools.back_end.name),
        &tools.back_end.description.layout,
        &covered,
        &passed,
        |package| tools.back_end.output(&tools.root, package),
    )?;
    let record = previous.unwrap_or_default().merged(&covered, failed);
    record.save(&path)?;
    if record.count() > 0 {
        println!(
            "{} failures of `{}` recorded in {}: `--failed` runs them again",
            record.count(),
            tools.back_end.name,
            path.display()
        );
    }
    Ok(all_passed)
}

/// Whether a part of a suite has anything to run: a module, or a binary of a suite of binaries
/// or of what failed. A named run builds no suite for its binaries alone otherwise.
fn runs(suite: &Suite, scope: &Scope<'_>, selected: &Selected) -> bool {
    !selected.modules.is_empty()
        || (!selected.binaries.is_empty()
            && (suite.run == Run::Binaries || matches!(scope, Scope::Failed(_))))
}

/// What a run ran: its reports, what it covered, what of that failed, and how long each part
/// took.
#[derive(Default)]
struct Ran {
    reports: Vec<SuiteReport>,
    covered: Record,
    failed: Record,
    /// The modules and binaries of plain builds whose run matched the native one.
    passed: Record,
    took: Vec<(Part, Duration)>,
}

/// How many of the slowest parts a run lists.
const SLOWEST: usize = 8;

impl Ran {
    /// Takes in `report`, of `selected` of `part`. A run told not to run its entries covers
    /// nothing, so it clears no failure of them it never ran.
    fn take(
        &mut self,
        part: &Part,
        selected: &Selected,
        report: SuiteReport,
        no_run: bool,
        took: Duration,
    ) {
        self.took.push((part.clone(), took));
        if !no_run {
            for module in &selected.modules {
                self.covered.modules.insert((part.clone(), module.clone()));
            }
            for binary in &selected.binaries {
                self.covered.binaries.insert((part.clone(), binary.clone()));
            }
            for module in &selected.gone_modules {
                self.covered.modules.insert((part.clone(), module.clone()));
            }
            for binary in &selected.gone_binaries {
                self.covered.binaries.insert((part.clone(), binary.clone()));
            }
            if selected.coverage == Coverage::Whole {
                self.covered.wholes.insert(part.clone());
            }
        }
        let ran_nothing = report.ran_nothing(no_run);
        // A report lists what it was asked for, in order, named for its variant.
        for (module, reported) in selected.modules.iter().zip(&report.modules) {
            if !reported.passed(ran_nothing) {
                self.failed.modules.insert((part.clone(), module.clone()));
            } else if !no_run && !ran_nothing && part.variant.is_none() {
                self.passed.modules.insert((part.clone(), module.clone()));
            }
        }
        for (binary, reported) in selected.binaries.iter().zip(&report.binaries) {
            if !reported.passed(ran_nothing) {
                self.failed.binaries.insert((part.clone(), binary.clone()));
            } else if !no_run && !ran_nothing && part.variant.is_none() {
                self.passed.binaries.insert((part.clone(), binary.clone()));
            }
        }
        if !report.global.is_empty() {
            self.failed.wholes.insert(part.clone());
        }
        self.reports.push(report);
    }

    /// The parts that took longest, where the run's time went.
    fn print_slowest(&self) {
        let mut took: Vec<&(Part, Duration)> = self.took.iter().collect();
        took.sort_by_key(|(_, duration)| std::cmp::Reverse(*duration));
        for (part, duration) in took.into_iter().take(SLOWEST) {
            let name = match &part.variant {
                Some(variant) => format!("{} ({variant})", part.package),
                None => part.package.clone(),
            };
            println!("{name:<40} {:>8.1}s", duration.as_secs_f64());
        }
    }
}

/// Runs `suite` again against its dependencies published, with every report named for it.
fn run_published(
    suite: &Suite,
    selected: Selected,
    entries: &BTreeMap<String, Vec<String>>,
    tools: &Tools,
    config: &Config,
) -> Result<SuiteReport, RunnerError> {
    let mut report = match published::publish_suite(
        suite,
        &tools.root,
        &tools.rydshift,
        &tools.back_end,
        config.verbose,
    )? {
        Ok(variant) => run_suite(suite, selected, entries, tools, config, &variant)?,
        Err(failure) => SuiteReport {
            modules: Vec::new(),
            binaries: Vec::new(),
            global: vec![failure],
            run: StrategyRun::Run,
        },
    };
    report.name_for("published");
    Ok(report)
}

fn main() {
    match parse_arguments() {
        Ok(Arguments::Help) => println!("{USAGE}"),
        Ok(Arguments::Run(config)) => match run(config) {
            Ok(true) => {}
            Ok(false) => std::process::exit(1),
            Err(error) => {
                eprintln!("error: {error}");
                std::process::exit(1);
            }
        },
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(2);
        }
    }
}
