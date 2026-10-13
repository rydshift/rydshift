//! Test runner orchestration and command-line entry point.

mod arguments;
mod binaries;
mod compare;
mod fixtures;
mod process;
mod rejections;
mod reports;
mod typecheck;

use std::fs;

use arguments::{Arguments, Config, RunnerError, parse_arguments};
use binaries::{BinaryReport, list_binaries, run_binary};
use compare::run_entry;
use fixtures::{FixtureCompilation, build_mirror, compile_fixtures, list_entries, select_modules};
use process::{required_binary, workspace_root};
use rejections::check_rejections;
use reports::{ModuleReport, print_reports};
use typecheck::{TypeCheckReport, type_check};

fn run(config: Config) -> Result<bool, RunnerError> {
    let root = workspace_root()?;
    let rydshift = required_binary(&root, "rydshift")?;
    let fixture_probe = required_binary(&root, "fixture-probe")?;
    let all_entries = list_entries(&fixture_probe, &root, config.verbose)?;
    let modules = select_modules(&config, &all_entries)?;
    let binary_names = if config.requested_modules.is_empty() {
        list_binaries(&root)?
    } else {
        Vec::new()
    };
    build_mirror(&root, config.verbose)?;
    let output_directory = root.join("target/rydshift-fixtures");
    fs::create_dir_all(&output_directory).map_err(|error| {
        RunnerError::io(
            format!("failed to create {}", output_directory.display()),
            error,
        )
    })?;
    let mut reports = Vec::new();
    let mut compiled = Vec::new();
    let FixtureCompilation {
        modules: mut failures,
        binaries: mut binary_failures,
    } = compile_fixtures(
        &modules,
        &binary_names,
        &root,
        &rydshift,
        &output_directory,
        config.verbose,
    )?;
    for module in modules {
        let compile_failure = failures.remove(&module);
        if compile_failure.is_none() {
            compiled.push(module.clone());
        }
        reports.push(ModuleReport {
            name: module,
            compile_failure,
            type_errors: Vec::new(),
            entries: Vec::new(),
        });
    }
    let mut binary_reports = Vec::new();
    let mut compiled_binaries = Vec::new();
    for binary in binary_names {
        let compile_failure = binary_failures.remove(&binary);
        if compile_failure.is_none() {
            compiled_binaries.push(binary.clone());
        }
        binary_reports.push(BinaryReport {
            name: binary,
            compile_failure,
            type_errors: Vec::new(),
            comparison: None,
        });
    }
    let TypeCheckReport {
        per_module: mut type_errors,
        per_binary: mut binary_type_errors,
        global,
    } = type_check(
        &root,
        &output_directory,
        &compiled,
        &compiled_binaries,
        config.verbose,
    )?;
    for report in &mut reports {
        if let Some(errors) = type_errors.remove(&report.name) {
            report.type_errors = errors;
        }
    }
    for report in &mut binary_reports {
        if let Some(errors) = binary_type_errors.remove(&report.name) {
            report.type_errors = errors;
        }
    }
    if global.is_empty() && !config.no_run {
        for report in &mut reports {
            if report.compile_failure.is_some() || !report.type_errors.is_empty() {
                continue;
            }
            let entries = all_entries.get(&report.name).ok_or_else(|| {
                RunnerError::Message(format!("missing entry list for `{}`", report.name))
            })?;
            for entry in entries {
                report.entries.push(run_entry(
                    &report.name,
                    entry,
                    &root,
                    &fixture_probe,
                    config.verbose,
                )?);
            }
        }
    }
    if global.is_empty() && !config.no_run {
        for report in &mut binary_reports {
            if !report.type_checked() {
                continue;
            }
            report.comparison = Some(run_binary(
                &report.name,
                &root,
                &output_directory,
                config.verbose,
            )?);
        }
    }
    // The rejection suite runs with the full suite, not for a module subset.
    let rejections = if config.requested_modules.is_empty() {
        check_rejections(&root, &rydshift, config.verbose)?
    } else {
        Vec::new()
    };
    print_reports(&reports, &global, &rejections, &binary_reports, &config);
    let binaries_passed = binary_reports.iter().all(|report| {
        if config.no_run {
            report.type_checked()
        } else {
            report.passed()
        }
    });
    Ok(global.is_empty()
        && reports.iter().all(|report| report.passed(config.no_run))
        && rejections
            .iter()
            .all(|rejection| rejection.problem.is_none())
        && binaries_passed)
}

fn main() {
    match parse_arguments() {
        Ok(Arguments::Help) => {
            println!("usage: test-runner [-v|--verbose] [--no-run] [MODULE ...]");
        }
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
