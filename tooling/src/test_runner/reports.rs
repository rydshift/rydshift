//! Fixture result structures and report printing.

use super::arguments::Config;
use super::compare::EntryReport;
use super::fixtures::CompileFailure;
use super::process::text;
use super::rejections::RejectReport;
use super::suite::SuiteReport;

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

fn verdict(passed: bool) -> &'static str {
    if passed { "PASS" } else { "FAIL" }
}

pub(super) fn print_reports(suites: &[SuiteReport], rejections: &[RejectReport], config: &Config) {
    for suite in suites {
        print_details(suite, config);
    }
    for rejection in rejections {
        if let Some(problem) = &rejection.problem {
            println!("fail/{}: {problem}", rejection.name);
        }
    }
    println!();
    println!("Module                         Result");
    println!("-----------------------------  ------");
    let mut passed_modules = 0_usize;
    let mut failed_modules = 0_usize;
    for suite in suites {
        for report in &suite.modules {
            let passed = suite.global.is_empty() && report.passed(config.no_run);
            if passed {
                passed_modules += 1;
            } else {
                failed_modules += 1;
            }
            println!("{:<29}  {}", report.name, verdict(passed));
        }
    }
    for rejection in rejections {
        let name = format!("fail/{}", rejection.name);
        println!("{name:<29}  {}", verdict(rejection.problem.is_none()));
    }
    let mut passed_binaries = 0_usize;
    let mut binaries = 0_usize;
    for suite in suites {
        for report in &suite.binaries {
            let passed = suite.global.is_empty() && report.passed(config.no_run);
            binaries += 1;
            if passed {
                passed_binaries += 1;
            }
            let name = format!("bin/{}", report.name);
            println!("{name:<29}  {}", verdict(passed));
        }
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
        "Totals: {passed_modules} modules passed, {failed_modules} modules failed, {passed_entries} entries passed, {failed_entries} entries failed, {rejected}/{} rejections",
        rejections.len()
    );
    if binaries != 0 {
        totals.push_str(&format!(", {passed_binaries}/{binaries} binaries"));
    }
    println!("{totals}");
}
