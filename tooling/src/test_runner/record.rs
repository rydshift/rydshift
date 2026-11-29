//! What failed in the last runs of each back end, which `--failed` runs again. A run replaces
//! what the record says of everything it covered and keeps the rest, so a run of a few modules
//! forgets no failure it did not run.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use super::arguments::RunnerError;

/// Where the records are kept, `target/test-runner` of the workspace by default.
const RECORD_DIRECTORY: &str = "RYDSHIFT_TEST_RECORD";

/// A suite's build in one variant: its plain build, or the variant its suffix names.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Part {
    pub(super) package: String,
    pub(super) variant: Option<String>,
}

impl Part {
    pub(super) fn plain(package: &str) -> Self {
        Self {
            package: package.to_owned(),
            variant: None,
        }
    }

    pub(super) fn variant(package: &str, suffix: &str) -> Self {
        Self {
            package: package.to_owned(),
            variant: Some(suffix.to_owned()),
        }
    }
}

/// The modules, binaries and parts that failed, or that a run covered.
#[derive(Clone, Default)]
pub(super) struct Record {
    pub(super) modules: BTreeSet<(Part, String)>,
    pub(super) binaries: BTreeSet<(Part, String)>,
    /// Parts that failed by what belongs to no one module or binary, or that a run built whole.
    pub(super) wholes: BTreeSet<Part>,
    pub(super) rejections: BTreeSet<String>,
    pub(super) layouts: BTreeSet<String>,
    pub(super) projects: BTreeSet<String>,
}

/// Where the records and a run's progress are kept, `target/test-runner` of the workspace by
/// default.
pub(super) fn record_directory(root: &Path) -> PathBuf {
    env::var_os(RECORD_DIRECTORY).map_or_else(|| root.join("target/test-runner"), PathBuf::from)
}

/// The variant column of a part, `-` for its plain build.
const PLAIN: &str = "-";

impl Record {
    /// The file of `back_end`'s record.
    pub(super) fn path(root: &Path, back_end: &str) -> PathBuf {
        record_directory(root).join(format!("{back_end}.failed"))
    }

    /// What of the record is of `part`: its modules, binaries and whole.
    pub(super) fn of_part(&self, part: &Part) -> Self {
        let of = |named: &BTreeSet<(Part, String)>| -> BTreeSet<(Part, String)> {
            named
                .iter()
                .filter(|(named_part, _)| named_part == part)
                .cloned()
                .collect()
        };
        Self {
            modules: of(&self.modules),
            binaries: of(&self.binaries),
            wholes: self
                .wholes
                .iter()
                .filter(|whole| *whole == part)
                .cloned()
                .collect(),
            rejections: BTreeSet::new(),
            layouts: BTreeSet::new(),
            projects: BTreeSet::new(),
        }
    }

    /// The record at `path`, or `None` where no run has written one.
    pub(super) fn load(path: &Path) -> Result<Option<Self>, RunnerError> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(RunnerError::io(
                    format!("failed to read {}", path.display()),
                    error,
                ));
            }
        };
        let mut record = Self::default();
        for line in text.lines().filter(|line| !line.is_empty()) {
            let fields: Vec<&str> = line.split('\t').collect();
            let part = |package: &str, variant: &str| Part {
                package: package.to_owned(),
                variant: (variant != PLAIN).then(|| variant.to_owned()),
            };
            match fields.as_slice() {
                ["module", package, variant, name] => {
                    record
                        .modules
                        .insert((part(package, variant), (*name).to_owned()));
                }
                ["binary", package, variant, name] => {
                    record
                        .binaries
                        .insert((part(package, variant), (*name).to_owned()));
                }
                ["whole", package, variant] => {
                    record.wholes.insert(part(package, variant));
                }
                ["rejection", name] => {
                    record.rejections.insert((*name).to_owned());
                }
                ["layout", name] => {
                    record.layouts.insert((*name).to_owned());
                }
                ["project", name] => {
                    record.projects.insert((*name).to_owned());
                }
                _ => {
                    return Err(RunnerError::Message(format!(
                        "{} holds a line the runner does not write: `{line}`",
                        path.display()
                    )));
                }
            }
        }
        Ok(Some(record))
    }

    /// Writes the record to `path`, whole or not at all.
    pub(super) fn save(&self, path: &Path) -> Result<(), RunnerError> {
        let variant = |part: &Part| part.variant.clone().unwrap_or_else(|| PLAIN.to_owned());
        let mut lines = Vec::new();
        for (part, name) in &self.modules {
            lines.push(format!(
                "module\t{}\t{}\t{name}",
                part.package,
                variant(part)
            ));
        }
        for (part, name) in &self.binaries {
            lines.push(format!(
                "binary\t{}\t{}\t{name}",
                part.package,
                variant(part)
            ));
        }
        for part in &self.wholes {
            lines.push(format!("whole\t{}\t{}", part.package, variant(part)));
        }
        lines.extend(
            self.rejections
                .iter()
                .map(|name| format!("rejection\t{name}")),
        );
        lines.extend(self.layouts.iter().map(|name| format!("layout\t{name}")));
        lines.extend(self.projects.iter().map(|name| format!("project\t{name}")));
        let mut text = lines.join("\n");
        text.push('\n');
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory).map_err(|error| {
                RunnerError::io(format!("failed to create {}", directory.display()), error)
            })?;
        }
        let written = path.with_extension("failed.partial");
        fs::write(&written, text).map_err(|error| {
            RunnerError::io(format!("failed to write {}", written.display()), error)
        })?;
        fs::rename(&written, path).map_err(|error| {
            RunnerError::io(format!("failed to replace {}", path.display()), error)
        })
    }

    /// What this record says once a run that covered `covered` and failed `failed` is taken in:
    /// every entry it covered is replaced by its result, and every other is kept.
    pub(super) fn merged(mut self, covered: &Self, failed: Self) -> Self {
        let kept = |(part, name): &(Part, String), covered_named: &BTreeSet<(Part, String)>| {
            !covered.wholes.contains(part) && !covered_named.contains(&(part.clone(), name.clone()))
        };
        self.modules.retain(|entry| kept(entry, &covered.modules));
        self.binaries.retain(|entry| kept(entry, &covered.binaries));
        self.wholes.retain(|part| !covered.wholes.contains(part));
        self.rejections
            .retain(|name| !covered.rejections.contains(name));
        self.layouts.retain(|name| !covered.layouts.contains(name));
        self.projects
            .retain(|name| !covered.projects.contains(name));
        self.modules.extend(failed.modules);
        self.binaries.extend(failed.binaries);
        self.wholes.extend(failed.wholes);
        self.rejections.extend(failed.rejections);
        self.layouts.extend(failed.layouts);
        self.projects.extend(failed.projects);
        self
    }

    /// Whether the record names anything of `part`.
    pub(super) fn touches(&self, part: &Part) -> bool {
        self.wholes.contains(part)
            || self.modules.iter().any(|(named, _)| named == part)
            || self.binaries.iter().any(|(named, _)| named == part)
    }

    /// Of `all`, what of `part` the record names: everything where the part failed whole.
    pub(super) fn named_of(
        &self,
        part: &Part,
        all: Vec<String>,
        named: &BTreeSet<(Part, String)>,
    ) -> Vec<String> {
        if self.wholes.contains(part) {
            return all;
        }
        all.into_iter()
            .filter(|name| named.contains(&(part.clone(), name.clone())))
            .collect()
    }

    /// How many failures the record holds.
    pub(super) fn count(&self) -> usize {
        [
            self.modules.len(),
            self.binaries.len(),
            self.wholes.len(),
            self.rejections.len(),
            self.layouts.len(),
            self.projects.len(),
        ]
        .into_iter()
        .fold(0, usize::saturating_add)
    }
}
