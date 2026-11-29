//! What a run ran, part by part: its reports, what it covered and what of that failed or passed.

use std::time::Duration;

use super::arguments::RunnerError;
use super::progress::Progress;
use super::record::{Part, Record};
use super::reports::Verdict;
use super::selection::{Coverage, Selected};
use super::suite::{SuiteReport, Tools};

/// What a run ran: its reports, what it covered, what of that failed, and how long each part
/// took.
#[derive(Default)]
pub(super) struct Ran {
    pub(super) reports: Vec<SuiteReport>,
    pub(super) covered: Record,
    pub(super) failed: Record,
    /// The modules and binaries of plain builds whose run matched the native one.
    pub(super) passed: Record,
    took: Vec<(Part, Duration)>,
}

/// How many of the slowest parts a run lists.
const SLOWEST: usize = 8;

impl Ran {
    /// Takes in `report`, of `selected` of `part`. A run told not to run its entries covers
    /// nothing, so it clears no failure of them it never ran.
    pub(super) fn take(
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
        // A suite that failed as a whole passed nothing, though no failure names a module of it.
        let kept = !no_run && !ran_nothing && part.variant.is_none() && report.global.is_empty();
        // A report lists what it was asked for, in order, named for its variant.
        for (module, reported) in selected.modules.iter().zip(&report.modules) {
            if !reported.passed(ran_nothing) {
                self.failed.modules.insert((part.clone(), module.clone()));
            } else if kept {
                self.passed.modules.insert((part.clone(), module.clone()));
            }
        }
        for (binary, reported) in selected.binaries.iter().zip(&report.binaries) {
            if !reported.passed(ran_nothing) {
                self.failed.binaries.insert((part.clone(), binary.clone()));
            } else if kept {
                self.passed.binaries.insert((part.clone(), binary.clone()));
            }
        }
        if !report.global.is_empty() {
            self.failed.wholes.insert(part.clone());
        }
        self.reports.push(report);
    }

    /// Keeps what `part` did as soon as it is done: what failed, the generated code of what
    /// passed, and that the run finished it.
    pub(super) fn keep(
        &self,
        progress: &mut Progress,
        tools: &Tools,
        part: &Part,
        previous: Option<&Record>,
    ) -> Result<(), RunnerError> {
        progress.finished(
            &tools.back_end,
            &tools.root,
            part,
            previous,
            (&self.covered, &self.failed, &self.passed),
        )
    }

    /// The parts that took longest, where the run's time went.
    pub(super) fn print_slowest(&self) {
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rydshift_ir::plugin::conformance::StrategyRun;

    use super::Ran;
    use crate::record::Part;
    use crate::reports::ModuleReport;
    use crate::selection::{Coverage, Selected};
    use crate::suite::SuiteReport;

    fn selected(modules: &[&str]) -> Selected {
        Selected {
            modules: modules.iter().map(|module| (*module).to_owned()).collect(),
            binaries: Vec::new(),
            coverage: Coverage::Whole,
            gone_modules: Vec::new(),
            gone_binaries: Vec::new(),
        }
    }

    fn report(modules: &[&str], global: Vec<String>) -> SuiteReport {
        SuiteReport {
            modules: modules
                .iter()
                .map(|module| ModuleReport {
                    name: (*module).to_owned(),
                    compile_failure: None,
                    type_errors: Vec::new(),
                    entries: Vec::new(),
                })
                .collect(),
            binaries: Vec::new(),
            global,
            run: StrategyRun::Run,
        }
    }

    #[test]
    fn a_suite_that_failed_whole_keeps_no_module_as_passed() {
        let part = Part::plain("suite");
        let mut ran = Ran::default();
        ran.take(
            &part,
            &selected(&["first", "second"]),
            report(&["first", "second"], vec!["no such module".to_owned()]),
            false,
            Duration::ZERO,
        );
        assert!(ran.passed.modules.is_empty());
        assert!(ran.failed.wholes.contains(&part));
    }

    #[test]
    fn a_suite_that_passed_keeps_its_modules() {
        let part = Part::plain("suite");
        let mut ran = Ran::default();
        ran.take(
            &part,
            &selected(&["first"]),
            report(&["first"], Vec::new()),
            false,
            Duration::ZERO,
        );
        assert!(ran.passed.modules.contains(&(part, "first".to_owned())));
    }
}
