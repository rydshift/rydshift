//! Test runner orchestration and command-line entry point.

mod arguments;
mod binaries;
#[path = "../capabilities.rs"]
mod capabilities;
mod check;
mod compare;
mod expected;
#[path = "../fixture_modules.rs"]
mod fixture_modules;
mod fixtures;
mod generated;
mod held;
mod host;
mod identity;
mod landed;
mod layouts;
mod natives;
mod pool;
mod process;
mod progress;
mod projects;
mod published;
mod ran;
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
use std::sync::Arc;
use std::time::Instant;

use rydshift_ir::plugin::conformance::StrategyRun;

use arguments::{Arguments, Config, RunnerError, USAGE, command_line, parse_arguments};
use capabilities::Status;
use fixtures::{Entries, check_requests, declared_modules, list_entries, prepare, select_modules};
use held::{module_key, published_key, rejection_key};
use layouts::check_layouts;
use natives::NativeRuns;
use process::{BackEnd, Compiler, required_binary, workspace_root};
use progress::Progress;
use projects::{PROJECTS, reaches, run_projects};
use published::Variant;
use ran::Ran;
use record::{Part, Record};
use rejections::check_rejections;
use reports::print_reports;
use selection::{Scope, Selected};
use suite::{SuiteReport, Tools, held_binaries, run_suite};
use suites::Suite;
use suites::{Run, SUITES};

/// The build of a suite as it is, as `--variant` names it.
const PLAIN: &str = "plain";
/// The build of a suite against its dependencies as published, as `--variant` names it.
const PUBLISHED: &str = "published";

/// Where a run's progress comes from: a new run of this command line, or a stopped one.
enum Start {
    Fresh(Vec<String>),
    Resumed(Progress),
}

fn run(config: Config, start: Start) -> Result<bool, RunnerError> {
    let started = Instant::now();
    let root = workspace_root()?;
    let mut progress = match start {
        Start::Fresh(arguments) => Progress::start(&root, arguments)?,
        Start::Resumed(progress) => progress,
    };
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
    let natives = Arc::new(NativeRuns::default());
    for name in config.back_ends() {
        let back_end = BackEnd::of(&root, &name, config.verbose)?;
        prepare(&back_end, &root, config.verbose)?;
        let tools = Tools {
            root: root.clone(),
            rydshift: rydshift.clone(),
            fixture_probe: fixture_probe.clone(),
            natives: Arc::clone(&natives),
            back_end,
        };
        passed &= run_back_end(&tools, &config, &entries, &mut progress)?;
    }
    progress.complete()?;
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

fn run_back_end(
    tools: &Tools,
    config: &Config,
    entries: &Entries,
    progress: &mut Progress,
) -> Result<bool, RunnerError> {
    let name = &tools.back_end.name;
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
        // back end's own decisions only by a back end that declares them, one of needs only by a
        // back end that expresses them, and one of the system's facilities only by a back end
        // whose output reaches them.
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
                .all(|need| tools.back_end.description.expresses.contains(need))
            && suite
                .facilities
                .iter()
                .all(|facility| tools.back_end.description.facilities.contains(facility));
        let mut modules = Vec::new();
        let mut unrun = Vec::new();
        for module in select_modules(config, suite, entries) {
            let key = module_key(suite.package, &module);
            if tools.back_end.held.checked(&key, built)? == Status::Held {
                modules.push(module);
            } else {
                unrun.push(module);
            }
        }
        // A module the command line names is run, or the run says why it is not.
        if !config.is_full() {
            for module in &unrun {
                let reason = if built {
                    tools
                        .back_end
                        .held
                        .unheld(&module_key(suite.package, module))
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
        if let Some(platform) = suite.platform.filter(|platform| !host::runs(*platform)) {
            println!(
                "{}: not run, as it runs on {}",
                suite.package,
                host::needed(platform)
            );
            continue;
        }
        let Some(suite_entries) = entries.get(suite.package) else {
            continue;
        };
        let binaries = if config.names_suite(suite) {
            held_binaries(suite, tools)?
        } else {
            Vec::new()
        };
        let plain = Part::plain(suite.package);
        let selected = scope.plain(config, &plain, modules.clone(), binaries.clone());
        if config.names_variant(PLAIN)
            && runs(suite, &scope, &selected)
            && !progress.done(name, &plain)
        {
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
            ran.keep(progress, tools, &plain, previous.as_ref())?;
        }
        if config.names_variant(PUBLISHED)
            && published::has_published(suite)
            && tools
                .back_end
                .held
                .checked(&published_key(suite.package), true)?
                == Status::Held
        {
            let part = Part::variant(suite.package, "published");
            if let Some(selected) = scope.variant(config, &part, modules.clone(), binaries.clone())
                && runs(suite, &scope, &selected)
                && !progress.done(name, &part)
            {
                let started = Instant::now();
                let report = run_published(suite, selected.clone(), suite_entries, tools, config)?;
                ran.take(&part, &selected, report, config.no_run, started.elapsed());
                ran.keep(progress, tools, &part, previous.as_ref())?;
            }
        }
        for strategy in strategies::strategies_of(&tools.back_end, suite)
            .filter(|strategy| config.names_variant(&strategy.suffix))
        {
            let part = Part::variant(suite.package, &strategy.suffix);
            let Some(selected) = scope.variant(config, &part, modules.clone(), binaries.clone())
            else {
                continue;
            };
            if !runs(suite, &scope, &selected) || progress.done(name, &part) {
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
            ran.keep(progress, tools, &part, previous.as_ref())?;
        }
    }
    let recorded = previous
        .as_ref()
        .map(|record| (&record.rejections, &record.layouts));
    // A reject fixture the command line names is checked, or the run says why it is not.
    for rejection in &config.requested_rejections {
        let key = rejection_key(rejection);
        if tools.back_end.held.status(&key)? != Status::Held {
            report_unrun(config, tools, tools.back_end.held.unheld(&key))?;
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
    let projects = run_back_end_projects(tools, config, &scope, &mut ran)?;
    print_reports(
        &tools.back_end,
        &ran.reports,
        &rejections,
        &layouts,
        &projects,
        config,
    );
    ran.print_slowest();
    let all_passed = ran
        .reports
        .iter()
        .all(|report| report.passed(config.no_run))
        && rejections
            .iter()
            .all(|rejection| rejection.problem.is_none())
        && layouts.iter().all(|layout| layout.problem.is_none())
        && projects.iter().all(|project| project.problem.is_none());
    let Ran {
        covered, failed, ..
    } = ran;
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

/// Runs the projects of the back end of `tools` the run covers, and takes in what each did. A
/// project the command line names that the back end does not reach is said not to be run.
fn run_back_end_projects(
    tools: &Tools,
    config: &Config,
    scope: &Scope<'_>,
    ran: &mut Ran,
) -> Result<Vec<projects::ProjectReport>, RunnerError> {
    for name in &config.requested_projects {
        if !PROJECTS
            .iter()
            .any(|project| project.name == name && reaches(&tools.back_end, project))
        {
            report_unrun(
                config,
                tools,
                format!(
                    "`project/{name}` is of a platform `{}` does not reach",
                    tools.back_end.name
                ),
            )?;
        }
    }
    let Some(checks) = scope.projects(config) else {
        return Ok(Vec::new());
    };
    let reports = run_projects(&tools.root, &tools.back_end, config, &checks)?;
    for report in &reports {
        ran.covered.projects.insert(report.name.clone());
        if report.problem.is_some() {
            ran.failed.projects.insert(report.name.clone());
        }
    }
    Ok(reports)
}

/// Whether a part of a suite has anything to run: a module, or a binary of a suite of binaries
/// or of what failed. A named run builds no suite for its binaries alone otherwise.
fn runs(suite: &Suite, scope: &Scope<'_>, selected: &Selected) -> bool {
    !selected.modules.is_empty()
        || (!selected.binaries.is_empty()
            && (suite.run == Run::Binaries || matches!(scope, Scope::Failed(_))))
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
    let given = command_line();
    let outcome = match parse_arguments(&given) {
        Ok(Arguments::Help) => {
            println!("{USAGE}");
            return;
        }
        Ok(Arguments::Run(config)) => run(config, Start::Fresh(given)),
        Ok(Arguments::Resume) => resume(),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(2);
        }
    };
    match outcome {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}

/// Goes on with the run a stopped session left: its own command line, less what it finished.
fn resume() -> Result<bool, RunnerError> {
    let progress = Progress::resumed(&workspace_root()?)?;
    match parse_arguments(progress.arguments())? {
        Arguments::Run(config) => {
            println!("resuming `test-runner {}`", progress.arguments().join(" "));
            run(config, Start::Resumed(progress))
        }
        Arguments::Resume | Arguments::Help => Err(RunnerError::Message(
            "the stopped run's command line asks for no run".to_owned(),
        )),
    }
}
