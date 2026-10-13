//! Fixture result structures and report printing.

use super::arguments::Config;
use super::binaries::BinaryReport;
use super::compare::EntryReport;
use super::fixtures::CompileFailure;
use super::process::text;
use super::rejections::RejectReport;

pub(super) struct ModuleReport {
    pub(super) name: String,
    pub(super) compile_failure: Option<CompileFailure>,
    pub(super) type_errors: Vec<String>,
    pub(super) entries: Vec<EntryReport>,
}

impl ModuleReport {
    pub(super) fn passed(&self, no_run: bool) -> bool {
        self.compile_failure.is_none()
            && self.type_errors.is_empty()
            && (no_run || self.entries.iter().all(|entry| entry.passed))
    }
}

fn compile_summary(failure: &CompileFailure) -> String {
    if failure.timed_out {
        return "compiler timed out".to_owned();
    }
    let stderr = text(&failure.stderr);
    let stdout = text(&failure.stdout);
    let message = stderr
        .lines()
        .find(|line| !line.trim().is_empty())
        .or_else(|| stdout.lines().find(|line| !line.trim().is_empty()));
    let diagnostic = message.unwrap_or("compiler produced no diagnostic");
    format!("compiler exited {}: {diagnostic}", failure.status)
}

pub(super) fn print_reports(
    reports: &[ModuleReport],
    global: &[String],
    rejections: &[RejectReport],
    binaries: &[BinaryReport],
    config: &Config,
) {
    for report in reports {
        println!("{}:", report.name);
        if let Some(failure) = &report.compile_failure {
            println!("  compile error: {}", compile_summary(failure));
            if config.verbose {
                println!(
                    "  stdout:\n{}\n  stderr:\n{}",
                    text(&failure.stdout),
                    text(&failure.stderr)
                );
            }
        } else if !report.type_errors.is_empty() {
            println!("  type errors:");
            for error in &report.type_errors {
                println!("    {error}");
            }
        } else if config.no_run {
            println!("  compiled and type-checked");
        } else {
            for entry in &report.entries {
                println!(
                    "  {}: {}",
                    entry.name,
                    if entry.passed { "pass" } else { &entry.detail }
                );
                if config.verbose && !entry.passed {
                    println!("{}", entry.full_detail);
                }
            }
        }
    }
    if !global.is_empty() {
        println!("global type-check errors:");
        for error in global {
            println!("  {error}");
        }
    }
    for rejection in rejections {
        if let Some(problem) = &rejection.problem {
            println!("fail/{}: {problem}", rejection.name);
        }
    }
    for report in binaries {
        println!("bin/{}:", report.name);
        if let Some(failure) = &report.compile_failure {
            println!("  compile error: {}", compile_summary(failure));
            if config.verbose {
                println!(
                    "  stdout:\n{}\n  stderr:\n{}",
                    text(&failure.stdout),
                    text(&failure.stderr)
                );
            }
        } else if !report.type_errors.is_empty() {
            println!("  type errors:");
            for error in &report.type_errors {
                println!("    {error}");
            }
        } else if config.no_run {
            println!("  compiled and type-checked");
        } else if let Some(comparison) = &report.comparison {
            println!(
                "  {}",
                if comparison.passed {
                    "pass"
                } else {
                    &comparison.detail
                }
            );
            if config.verbose && !comparison.passed {
                println!("{}", comparison.full_detail);
            }
        }
    }
    println!();
    println!("Module                         Result");
    println!("-----------------------------  ------");
    for report in reports {
        let passed = global.is_empty() && report.passed(config.no_run);
        println!(
            "{:<29}  {}",
            report.name,
            if passed { "PASS" } else { "FAIL" }
        );
    }
    let passed_modules = reports
        .iter()
        .filter(|report| global.is_empty() && report.passed(config.no_run))
        .count();
    let failed_modules = reports.len() - passed_modules;
    let passed_entries = reports
        .iter()
        .flat_map(|report| &report.entries)
        .filter(|entry| entry.passed)
        .count();
    let failed_entries = reports
        .iter()
        .flat_map(|report| &report.entries)
        .filter(|entry| !entry.passed)
        .count();
    for rejection in rejections {
        let name = format!("fail/{}", rejection.name);
        println!(
            "{name:<29}  {}",
            if rejection.problem.is_none() {
                "PASS"
            } else {
                "FAIL"
            }
        );
    }
    for report in binaries {
        let name = format!("bin/{}", report.name);
        let passed = if config.no_run {
            report.type_checked()
        } else {
            report.passed()
        };
        println!("{name:<29}  {}", if passed { "PASS" } else { "FAIL" });
    }
    let rejected = rejections
        .iter()
        .filter(|rejection| rejection.problem.is_none())
        .count();
    println!();
    let passed_binaries = binaries
        .iter()
        .filter(|report| {
            if config.no_run {
                report.type_checked()
            } else {
                report.passed()
            }
        })
        .count();
    if binaries.is_empty() {
        println!(
            "Totals: {passed_modules} modules passed, {failed_modules} modules failed, {passed_entries} entries passed, {failed_entries} entries failed, {rejected}/{} rejections",
            rejections.len()
        );
    } else {
        println!(
            "Totals: {passed_modules} modules passed, {failed_modules} modules failed, {passed_entries} entries passed, {failed_entries} entries failed, {rejected}/{} rejections, {passed_binaries}/{} binaries",
            rejections.len(),
            binaries.len()
        );
    }
}
