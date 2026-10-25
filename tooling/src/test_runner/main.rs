//! Test runner orchestration and command-line entry point.

mod arguments;
mod binaries;
mod compare;
#[path = "../fixture_modules.rs"]
mod fixture_modules;
mod fixtures;
mod identity;
mod layout;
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
mod typecheck;
mod written;

use std::collections::BTreeMap;
use std::time::Instant;

use arguments::{Arguments, Config, RunnerError, USAGE, parse_arguments};
use fixtures::{build_mirror, check_requests, declared_modules, list_entries, select_modules};
use layouts::check_layouts;
use process::{required_binary, workspace_root};
use published::Variant;
use rejections::check_rejections;
use reports::print_reports;
use suite::{SuiteReport, Tools, run_suite};
use suites::Suite;
use suites::{Run, SUITES};

fn run(config: Config) -> Result<bool, RunnerError> {
    let started = Instant::now();
    let root = workspace_root()?;
    let tools = Tools {
        rydshift: required_binary(&root, "rydshift-driver")?,
        fixture_probe: required_binary(&root, "fixture-probe")?,
        root,
    };
    let mut entries = list_entries(&tools.fixture_probe, &tools.root, config.verbose)?;
    // The probe lists what it runs; a suite that never runs has its modules and no entries,
    // and one of binaries alone has neither.
    for suite in SUITES {
        match suite.run {
            Run::Compared => {}
            Run::Never => {
                entries.insert(
                    suite.package.to_string(),
                    declared_modules(&tools.root, suite)?,
                );
            }
            Run::Binaries => {
                entries.insert(suite.package.to_string(), BTreeMap::new());
            }
        }
    }
    check_requests(&config, &entries)?;
    build_mirror(&tools.root, config.verbose)?;
    let mut reports = Vec::new();
    for suite in SUITES {
        let modules = select_modules(&config, suite, &entries);
        // A suite of binaries alone runs whenever binaries do.
        let binaries_only =
            suite.run == Run::Binaries && config.is_full() && config.names_suite(suite.package);
        let Some(suite_entries) = entries
            .get(suite.package)
            .filter(|_| !modules.is_empty() || binaries_only)
        else {
            continue;
        };
        let republished = published::has_published(suite) && config.is_full();
        let named = republished.then(|| modules.clone());
        reports.push(run_suite(
            suite,
            modules,
            suite_entries,
            &tools,
            &config,
            &Variant::plain(),
        )?);
        if let Some(modules) = named {
            reports.push(run_published(
                suite,
                modules.clone(),
                suite_entries,
                &tools,
                &config,
            )?);
        }
        if config.is_full() {
            for strategy in strategies::strategies_of(suite) {
                let variant = strategies::variant(strategy, &tools.root)?;
                let mut report = run_suite(
                    suite,
                    select_modules(&config, suite, &entries),
                    suite_entries,
                    &tools,
                    &config,
                    &variant,
                )?;
                report.name_for(strategy.suffix);
                reports.push(report);
            }
        }
    }
    // The rejection and layout suites run with everything, not for a subset of modules or
    // suites.
    let everything = config.is_full() && config.requested_suites.is_empty();
    let rejections = if everything {
        check_rejections(&tools.root, &tools.rydshift, &config)?
    } else {
        Vec::new()
    };
    let layouts = if everything {
        check_layouts(&tools.root, &tools.rydshift, &config)?
    } else {
        Vec::new()
    };
    print_reports(&reports, &rejections, &layouts, &config);
    println!(
        "Ran in {:.1}s with {} jobs",
        started.elapsed().as_secs_f64(),
        config.jobs
    );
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
    let mut report =
        match published::publish_suite(suite, &tools.root, &tools.rydshift, config.verbose)? {
            Ok(variant) => run_suite(suite, modules, entries, tools, config, &variant)?,
            Err(failure) => SuiteReport {
                modules: Vec::new(),
                binaries: Vec::new(),
                global: vec![failure],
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
