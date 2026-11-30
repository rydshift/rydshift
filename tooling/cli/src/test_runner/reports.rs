//! Fixture result structures and report printing.

use super::arguments::Config;
use super::compare::EntryReport;
use super::fixtures::CompileFailure;
use super::layouts::LayoutReport;
use super::process::{BackEnd, text};
use super::projects::ProjectReport;
use super::rejections::RejectReport;
use super::suite::SuiteReport;

pub(super) struct ModuleReport {
    pub(super) name: String,
    pub(super) compile_failure: Option<CompileFailure>,
    pub(super) type_errors: Vec<String>,
    pub(super) entries: Vec<EntryReport>,
}

/// A module or a binary of a suite, as the summary lists it.
pub(super) trait Verdict {
    fn name(&self) -> &str;
    /// Whether it did what was asked of it: with `no_run`, compiling and type-checking is all
    /// that was.
    fn passed(&self, no_run: bool) -> bool;
}

impl Verdict for ModuleReport {
    fn name(&self) -> &str {
        &self.name
    }

    fn passed(&self, no_run: bool) -> bool {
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

/// What stopped a module or binary before it ran: its compile error or its type errors.
/// Returns whether anything did.
fn print_blocked(
    compile_failure: Option<&CompileFailure>,
    type_errors: &[String],
    config: &Config,
) -> bool {
    if let Some(failure) = compile_failure {
        println!("  compile error: {}", compile_summary(failure));
        if config.verbose {
            println!(
                "  stdout:\n{}\n  stderr:\n{}",
                text(&failure.stdout),
                text(&failure.stderr)
            );
        }
        true
    } else if !type_errors.is_empty() {
        println!("  type errors:");
        for error in type_errors {
            println!("    {error}");
        }
        true
    } else if config.no_run {
        println!("  compiled and type-checked");
        true
    } else {
        false
    }
}

fn print_entry(label: &str, entry: &EntryReport, config: &Config) {
    println!(
        "  {label}{}",
        if entry.passed { "pass" } else { &entry.detail }
    );
    if config.verbose && !entry.passed {
        println!("{}", entry.full_detail);
    }
}

fn print_details(suite: &SuiteReport, config: &Config) {
    for report in &suite.modules {
        println!("{}:", report.name);
        if !print_blocked(report.compile_failure.as_ref(), &report.type_errors, config) {
            for entry in &report.entries {
                print_entry(&format!("{}: ", entry.name), entry, config);
            }
        }
    }
    if !suite.global.is_empty() {
        println!("suite errors:");
        for error in &suite.global {
            println!("  {error}");
        }
    }
    for report in &suite.binaries {
        println!("bin/{}:", report.name);
        if !print_blocked(report.compile_failure.as_ref(), &report.type_errors, config)
            && let Some(comparison) = &report.comparison
        {
            print_entry("", comparison, config);
        }
    }
}

/// The name of each report `reports` gives of a suite, and whether it passed: a suite with a
/// failure of its own fails every report in it.
fn verdicts<'report, Report: Verdict + 'report>(
    suites: &'report [SuiteReport],
    reports: impl Fn(&'report SuiteReport) -> &'report [Report],
    config: &Config,
) -> Vec<(&'report str, bool)> {
    suites
        .iter()
        .flat_map(|suite| {
            reports(suite).iter().map(|report| {
                (
                    report.name(),
                    suite.global.is_empty() && report.passed(suite.ran_nothing(config.no_run)),
                )
            })
        })
        .collect()
}

fn verdict(passed: bool) -> &'static str {
    if passed { "PASS" } else { "FAIL" }
}

pub(super) fn print_reports(
    back_end: &BackEnd,
    suites: &[SuiteReport],
    rejections: &[RejectReport],
    layouts: &[LayoutReport],
    projects: &[ProjectReport],
    config: &Config,
) {
    for suite in suites {
        print_details(suite, config);
    }
    for rejection in rejections {
        if let Some(problem) = &rejection.problem {
            println!("fail/{}: {problem}", rejection.name);
        }
    }
    for layout in layouts {
        if let Some(problem) = &layout.problem {
            println!("crates/{}: {problem}", layout.name);
        }
    }
    for project in projects {
        if let Some(problem) = &project.problem {
            println!("project/{}: {problem}", project.name);
        }
    }
    println!();
    println!("Module                         Result");
    println!("-----------------------------  ------");
    let modules = verdicts(suites, |suite| suite.modules.as_slice(), config);
    for (name, passed) in &modules {
        println!("{name:<29}  {}", verdict(*passed));
    }
    let passed_modules = modules.iter().filter(|(_, passed)| *passed).count();
    let failed_modules = modules.len().saturating_sub(passed_modules);
    for rejection in rejections {
        let name = format!("fail/{}", rejection.name);
        println!("{name:<29}  {}", verdict(rejection.problem.is_none()));
    }
    for layout in layouts {
        let name = format!("crates/{}", layout.name);
        println!("{name:<29}  {}", verdict(layout.problem.is_none()));
    }
    for project in projects {
        let name = format!("project/{}", project.name);
        println!("{name:<29}  {}", verdict(project.problem.is_none()));
    }
    let binary_verdicts = verdicts(suites, |suite| suite.binaries.as_slice(), config);
    let binaries = binary_verdicts.len();
    let passed_binaries = binary_verdicts.iter().filter(|(_, passed)| *passed).count();
    for (name, passed) in &binary_verdicts {
        let name = format!("bin/{name}");
        println!("{name:<29}  {}", verdict(*passed));
    }
    let entries = || {
        suites
            .iter()
            .flat_map(|suite| &suite.modules)
            .flat_map(|report| &report.entries)
    };
    let passed_entries = entries().filter(|entry| entry.passed).count();
    let failed_entries = entries().filter(|entry| !entry.passed).count();
    let rejected = rejections
        .iter()
        .filter(|rejection| rejection.problem.is_none())
        .count();
    println!();
    let mut totals = format!(
        "Totals for {}: {passed_modules} modules passed, {failed_modules} modules failed, {passed_entries} entries passed, {failed_entries} entries failed, {rejected}/{} rejections",
        back_end.name,
        rejections.len()
    );
    if binaries != 0 {
        totals.push_str(&format!(", {passed_binaries}/{binaries} binaries"));
    }
    if !layouts.is_empty() {
        let laid_out = layouts
            .iter()
            .filter(|layout| layout.problem.is_none())
            .count();
        totals.push_str(&format!(", {laid_out}/{} layouts", layouts.len()));
    }
    if !projects.is_empty() {
        let projects_passed = projects
            .iter()
            .filter(|project| project.problem.is_none())
            .count();
        totals.push_str(&format!(", {projects_passed}/{} projects", projects.len()));
    }
    println!("{totals}");
}
