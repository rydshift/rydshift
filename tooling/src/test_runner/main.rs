//! Test runner orchestration and command-line entry point.

mod arguments;
mod binaries;
mod compare;
mod fixtures;
mod identity;
mod layout;
mod pool;
mod process;
mod published;
mod rejections;
mod reports;
mod suite;
#[path = "../suites.rs"]
mod suites;
mod typecheck;

use std::time::Instant;

use arguments::{Arguments, Config, RunnerError, USAGE, parse_arguments};
use fixtures::{build_mirror, check_requests, list_entries, select_modules};
use process::{required_binary, workspace_root};
use published::Variant;
use rejections::check_rejections;
use reports::print_reports;
use suite::{SuiteReport, Tools, run_suite};
use suites::SUITES;
use suites::Suite;

fn run(config: Config) -> Result<bool, RunnerError> {
    let started = Instant::now();
    let root = workspace_root()?;
    let tools = Tools {
        rydshift: required_binary(&root, "rydshift")?,
        fixture_probe: required_binary(&root, "fixture-probe")?,
        root,
    };
    let entries = list_entries(&tools.fixture_probe, &tools.root, config.verbose)?;
    check_requests(&config, &entries)?;
    build_mirror(&tools.root, config.verbose)?;
    let mut reports = Vec::new();
    for suite in SUITES {
        let modules = select_modules(&config, suite, &entries);
        let Some(suite_entries) = entries.get(suite.package).filter(|_| !modules.is_empty()) else {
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
                modules,
                suite_entries,
                &tools,
                &config,
            )?);
        }
    }
    // The rejection suite runs with everything, not for a subset of modules or suites.
    let rejections = if config.is_full() && config.requested_suites.is_empty() {
        check_rejections(&tools.root, &tools.rydshift, &config)?
    } else {
        Vec::new()
    };
    print_reports(&reports, &rejections, &config);
    println!(
        "Ran in {:.1}s with {} jobs",
        started.elapsed().as_secs_f64(),
        config.jobs
    );
    Ok(reports.iter().all(|report| report.passed(config.no_run))
        && rejections
            .iter()
            .all(|rejection| rejection.problem.is_none()))
}

/// Runs `suite` again against its dependencies published, with every report named for it.
fn run_published(
    suite: &Suite,
    modules: Vec<String>,
    entries: &std::collections::BTreeMap<String, Vec<String>>,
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
    for module in &mut report.modules {
        module.name = format!("{} (published)", module.name);
    }
    for binary in &mut report.binaries {
        binary.name = format!("{} (published)", binary.name);
    }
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
