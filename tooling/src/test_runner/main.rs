//! Test runner orchestration and command-line entry point.

mod arguments;
mod binaries;
mod check;
mod compare;
mod expected;
#[path = "../fixture_modules.rs"]
mod fixture_modules;
mod fixtures;
mod identity;
mod landed;
mod layouts;
mod pool;
mod process;
mod published;
mod rejections;
mod reports;
mod strategies;
mod suite;
#[path = "../suites.rs"]
mod suites;

use std::collections::BTreeMap;
use std::time::Instant;

use rydshift_ir::plugin::conformance::StrategyRun;

use arguments::{Arguments, Config, RunnerError, USAGE, parse_arguments};
use fixtures::{Entries, check_requests, declared_modules, list_entries, prepare, select_modules};
use layouts::check_layouts;
use process::{BackEnd, Compiler, required_binary, workspace_root};
use published::Variant;
use rejections::check_rejections;
use reports::print_reports;
use suite::{SuiteReport, Tools, run_suite};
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
    check_requests(&config, &entries)?;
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
/// Runs every suite with the back end of `tools`, and reports what each did.
fn run_back_end(tools: &Tools, config: &Config, entries: &Entries) -> Result<bool, RunnerError> {
    let mut reports = Vec::new();
    let landed = |suite: &Suite| -> Vec<String> {
        select_modules(config, suite, entries)
            .into_iter()
            .filter(|module| tools.back_end.landed.module(suite.package, module))
            .collect()
    };
    for suite in SUITES {
        // A suite of a platform's bindings is built only by a back end that reaches it, one of a
        // back end's own decisions only by a back end that declares them, and one of needs only
        // by a back end that expresses them.
        if suite
            .platform
            .is_some_and(|platform| !tools.back_end.description.reaches.contains(&platform))
            || suite
                .decides
                .iter()
                .any(|key| !tools.back_end.description.decisions.contains(*key))
            || suite
                .needs
                .iter()
                .any(|need| !tools.back_end.description.expresses.contains(need))
        {
            continue;
        }
        let modules = landed(suite);
        // A suite of binaries alone runs whenever binaries do.
        let binaries_only = suite.run == Run::Binaries
            && config.is_full()
            && config.names_suite(suite.package)
            && tools.back_end.landed.any_binary(suite.package);
        let Some(suite_entries) = entries
            .get(suite.package)
            .filter(|_| !modules.is_empty() || binaries_only)
        else {
            continue;
        };
        let republished = published::has_published(suite)
            && config.is_full()
            && tools.back_end.landed.published(suite.package);
        let named = republished.then(|| modules.clone());
        reports.push(run_suite(
            suite,
            modules,
            suite_entries,
            tools,
            config,
            &Variant::plain(),
        )?);
        if let Some(modules) = named {
            reports.push(run_published(suite, modules, suite_entries, tools, config)?);
        }
        if config.is_full() {
            for strategy in strategies::strategies_of(&tools.back_end, suite) {
                let variant = strategies::variant(strategy, &tools.back_end, &tools.root)?;
                let mut report =
                    run_suite(suite, landed(suite), suite_entries, tools, config, &variant)?;
                report.name_for(&strategy.suffix);
                reports.push(report);
            }
        }
    }
    // The rejection and layout suites run with everything, not for a subset of modules or
    // suites.
    let everything = config.is_full() && config.requested_suites.is_empty();
    let rejections = if everything {
        check_rejections(&tools.root, &tools.rydshift, &tools.back_end, config)?
    } else {
        Vec::new()
    };
    let layouts = if everything {
        check_layouts(&tools.root, &tools.rydshift, &tools.back_end, config)?
    } else {
        Vec::new()
    };
    print_reports(&tools.back_end, &reports, &rejections, &layouts, config);
    Ok(reports.iter().all(|report| report.passed(config.no_run))
        && rejections
            .iter()
            .all(|rejection| rejection.problem.is_none())
        && layouts.iter().all(|layout| layout.problem.is_none()))
}

/// Runs `suite` again against its dependencies published, with every report named for it.
fn run_published(
    suite: &Suite,
    modules: Vec<String>,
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
        Ok(variant) => run_suite(suite, modules, entries, tools, config, &variant)?,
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
