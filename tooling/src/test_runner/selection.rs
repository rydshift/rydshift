//! What a run covers of each suite: what the command line names, or what the record of the last
//! runs says failed.

use std::collections::BTreeSet;

use super::arguments::Config;
use super::record::{Part, Record};

/// Where a run's selection comes from.
pub(super) enum Scope<'record> {
    /// The command line: everything, or the suites and modules it names.
    Named,
    /// What the last runs failed.
    Failed(&'record Record),
}

/// How much of a suite's part a run builds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Coverage {
    /// All of it, so what belongs to no one module or binary is judged too.
    Whole,
    /// Some modules or binaries of it.
    Partial,
}

/// What a run covers of a suite in one variant.
#[derive(Clone)]
pub(super) struct Selected {
    pub(super) modules: Vec<String>,
    pub(super) binaries: Vec<String>,
    pub(super) coverage: Coverage,
    /// What the record names of the part that the suite no longer has, which the run covers:
    /// nothing can fail of it any more.
    pub(super) gone_modules: Vec<String>,
    pub(super) gone_binaries: Vec<String>,
}

/// Which of a kind of check, rejections, layouts or projects, a run covers.
pub(super) enum Checks<'record> {
    Every,
    Only(&'record BTreeSet<String>),
}

impl Checks<'_> {
    pub(super) fn covers(&self, name: &str) -> bool {
        match self {
            Self::Every => true,
            Self::Only(names) => names.contains(name),
        }
    }

    /// What of `recorded` a run of these checks covers: each it checks, and each whose fixture
    /// no longer exists, which nothing can fail of any more.
    pub(super) fn covered<'names>(
        &'names self,
        recorded: &'names BTreeSet<String>,
    ) -> impl Iterator<Item = &'names String> {
        let names = match self {
            Self::Every => recorded,
            Self::Only(names) => *names,
        };
        names.iter()
    }
}

impl<'record> Scope<'record> {
    /// What the run covers of the plain build of a suite, of its `modules` and `binaries`
    /// (each the landed ones the command line names).
    pub(super) fn plain(
        &self,
        config: &Config,
        part: &Part,
        modules: Vec<String>,
        binaries: Vec<String>,
    ) -> Selected {
        match self {
            Self::Named if config.is_full() => Selected {
                modules,
                binaries,
                coverage: Coverage::Whole,
                gone_modules: Vec::new(),
                gone_binaries: Vec::new(),
            },
            Self::Named => Selected {
                modules,
                binaries: Vec::new(),
                coverage: Coverage::Partial,
                gone_modules: Vec::new(),
                gone_binaries: Vec::new(),
            },
            Self::Failed(record) => failed(record, part, modules, binaries),
        }
    }

    /// What the run covers of a variant of a suite, published or of a strategy: what it covers
    /// of the plain build, the modules named built as the variant builds them, so a change is
    /// checked in every variant without the rest of the suite; what failed of it with `--failed`.
    pub(super) fn variant(
        &self,
        config: &Config,
        part: &Part,
        modules: Vec<String>,
        binaries: Vec<String>,
    ) -> Option<Selected> {
        match self {
            Self::Named => Some(self.plain(config, part, modules, binaries)),
            Self::Failed(record) => record
                .touches(part)
                .then(|| failed(record, part, modules, binaries)),
        }
    }

    /// The rejections the run checks, if any: those the command line names, or every one where it
    /// names nothing.
    pub(super) fn rejections<'checks>(&self, config: &'checks Config) -> Option<Checks<'checks>>
    where
        'record: 'checks,
    {
        match self {
            Self::Named if !config.requested_rejections.is_empty() => {
                Some(Checks::Only(&config.requested_rejections))
            }
            Self::Named => everything(config).then_some(Checks::Every),
            Self::Failed(record) => {
                (!record.rejections.is_empty()).then_some(Checks::Only(&record.rejections))
            }
        }
    }

    /// The layouts the run checks, if any.
    pub(super) fn layouts(&self, config: &Config) -> Option<Checks<'record>> {
        match self {
            Self::Named => everything(config).then_some(Checks::Every),
            Self::Failed(record) => {
                (!record.layouts.is_empty()).then_some(Checks::Only(&record.layouts))
            }
        }
    }

    /// The projects the run runs, if any: those the command line names, or every one where it
    /// covers everything.
    pub(super) fn projects<'checks>(&self, config: &'checks Config) -> Option<Checks<'checks>>
    where
        'record: 'checks,
    {
        match self {
            Self::Named if !config.requested_projects.is_empty() => {
                Some(Checks::Only(&config.requested_projects))
            }
            Self::Named => everything(config).then_some(Checks::Every),
            Self::Failed(record) => {
                (!record.projects.is_empty()).then_some(Checks::Only(&record.projects))
            }
        }
    }
}

/// Whether the command line names everything: no module and no suite.
fn everything(config: &Config) -> bool {
    config.is_full() && config.requested_suites.is_empty()
}

fn failed(record: &Record, part: &Part, modules: Vec<String>, binaries: Vec<String>) -> Selected {
    let gone = |named: &BTreeSet<(Part, String)>, all: &[String]| -> Vec<String> {
        named
            .iter()
            .filter(|(named_part, name)| named_part == part && !all.contains(name))
            .map(|(_, name)| name.clone())
            .collect()
    };
    Selected {
        gone_modules: gone(&record.modules, &modules),
        gone_binaries: gone(&record.binaries, &binaries),
        modules: record.named_of(part, modules, &record.modules),
        binaries: record.named_of(part, binaries, &record.binaries),
        coverage: if record.wholes.contains(part) {
            Coverage::Whole
        } else {
            Coverage::Partial
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, Coverage, Part, Scope};

    fn naming(modules: &[&str]) -> Config {
        Config {
            verbose: false,
            no_run: false,
            jobs: 1,
            requested_suites: Vec::new(),
            requested_modules: modules.iter().map(|module| (*module).to_owned()).collect(),
            requested_rejections: std::collections::BTreeSet::new(),
            requested_projects: std::collections::BTreeSet::new(),
            back_ends: Vec::new(),
            failed: false,
            requested_variants: Vec::new(),
        }
    }

    #[test]
    fn a_named_module_is_built_in_each_variant_of_its_suite_and_nothing_else_is()
    -> Result<(), String> {
        let config = naming(&["peek_mut"]);
        let selected = Scope::Named
            .variant(
                &config,
                &Part::variant("fixtures", "abort"),
                vec!["peek_mut".to_owned()],
                vec!["binary_unit".to_owned()],
            )
            .ok_or("a named module is not selected in the variant")?;
        assert_eq!(selected.modules, ["peek_mut"]);
        assert!(selected.binaries.is_empty());
        assert!(selected.coverage == Coverage::Partial);
        Ok(())
    }

    #[test]
    fn a_named_reject_fixture_is_checked_alone() {
        let mut config = naming(&[]);
        config
            .requested_rejections
            .insert("typescript_wrapping".to_owned());
        assert!(!config.is_full());
        let checks = Scope::Named.rejections(&config);
        assert!(
            checks
                .as_ref()
                .is_some_and(|checks| checks.covers("typescript_wrapping"))
        );
        assert!(!checks.is_some_and(|checks| checks.covers("type_error")));
    }

    #[test]
    fn a_named_project_is_run_alone() {
        let mut config = naming(&[]);
        config.requested_projects.insert("web".to_owned());
        assert!(!config.is_full());
        assert!(Scope::Named.rejections(&config).is_none());
        assert!(Scope::Named.layouts(&config).is_none());
        let checks = Scope::Named.projects(&config);
        assert!(checks.as_ref().is_some_and(|checks| checks.covers("web")));
        assert!(!checks.is_some_and(|checks| checks.covers("apple/macos")));
    }

    #[test]
    fn a_full_run_builds_each_variant_whole() -> Result<(), String> {
        let config = naming(&[]);
        let selected = Scope::Named
            .variant(
                &config,
                &Part::variant("fixtures", "abort"),
                vec!["peek_mut".to_owned(), "sum_drops".to_owned()],
                vec!["binary_unit".to_owned()],
            )
            .ok_or("a full run does not select a variant")?;
        assert_eq!(selected.binaries, ["binary_unit"]);
        assert!(selected.coverage == Coverage::Whole);
        Ok(())
    }
}
