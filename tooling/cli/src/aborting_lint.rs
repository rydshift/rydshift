//! Whether Swift the aborting generator wrote adds a lint violation its source does not already
//! have. Ordinary runs leave the generated tree out of SwiftLint; this is the check that the
//! rewrite itself does not introduce one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

/// How many files one `swiftlint` invocation takes. Naming each file, rather than its directory,
/// is what lints a path `.swiftlint.yml` excludes from ordinary runs.
const FILES_AT_ONCE: usize = 200;

/// A SwiftLint violation, as the rule and the reason it gives.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct ViolationKind {
    pub rule: String,
    pub reason: String,
}

#[derive(Deserialize)]
struct Reported {
    file: String,
    rule_id: String,
    reason: String,
}

/// The violations `output` has more of than `source`, one line per file and kind.
pub(crate) fn introduced(
    source: &BTreeMap<String, BTreeMap<ViolationKind, u32>>,
    output: &BTreeMap<String, BTreeMap<ViolationKind, u32>>,
) -> Vec<String> {
    let mut extra = Vec::new();
    for (file, output_counts) in output {
        let source_counts = source.get(file);
        for (kind, output_count) in output_counts {
            let source_count = source_counts
                .and_then(|counts| counts.get(kind))
                .copied()
                .unwrap_or(0);
            if *output_count > source_count {
                let added = output_count.saturating_sub(source_count);
                let rule = &kind.rule;
                let reason = &kind.reason;
                extra.push(format!(
                    "{file}: {rule} ({reason}), {added} more than its source"
                ));
            }
        }
    }
    extra
}

/// Fails when the files of `output` have a lint violation the files of `source`, keyed the same
/// way, do not already have at least as often.
pub(crate) fn lint_paths(
    root: &Path,
    source: &BTreeMap<String, PathBuf>,
    output: &BTreeMap<String, PathBuf>,
) -> Result<(), String> {
    let source_counts = counts(root, source)?;
    let output_counts = counts(root, output)?;
    let extra = introduced(&source_counts, &output_counts);
    if extra.is_empty() {
        return Ok(());
    }
    Err(format!(
        "generated Swift adds lint violations:\n{}",
        extra.join("\n")
    ))
}

fn counts(
    root: &Path,
    files: &BTreeMap<String, PathBuf>,
) -> Result<BTreeMap<String, BTreeMap<ViolationKind, u32>>, String> {
    let mut canonical_keys = BTreeMap::new();
    let mut paths = Vec::new();
    for (key, path) in files {
        let canonical = std::fs::canonicalize(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        canonical_keys.insert(canonical.clone(), key.clone());
        paths.push(canonical);
    }
    paths.sort();
    let mut found: BTreeMap<String, BTreeMap<ViolationKind, u32>> = BTreeMap::new();
    for batch in paths.chunks(FILES_AT_ONCE) {
        for reported in swiftlint(root, batch)? {
            let path = PathBuf::from(&reported.file);
            let canonical = std::fs::canonicalize(&path).unwrap_or(path);
            let Some(key) = canonical_keys.get(&canonical) else {
                return Err(format!(
                    "swiftlint reported {}, which is not a file of this part",
                    reported.file
                ));
            };
            let kind = ViolationKind {
                rule: reported.rule_id,
                reason: reported.reason,
            };
            let count = found
                .entry(key.clone())
                .or_default()
                .entry(kind)
                .or_default();
            *count = count.saturating_add(1);
        }
    }
    Ok(found)
}

/// SwiftLint's JSON report for `files`. Exit 0 is a clean report and exit 2 is a report of
/// violations; either is the report. The config excludes the generated tree, and each file is
/// passed on its own so that exclusion does not apply.
fn swiftlint(root: &Path, files: &[PathBuf]) -> Result<Vec<Reported>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let config = root.join(".swiftlint.yml");
    let output = Command::new("swiftlint")
        .arg("lint")
        .arg("--config")
        .arg(&config)
        .arg("--reporter")
        .arg("json")
        .arg("--no-cache")
        .args(files)
        .current_dir(root)
        .output()
        .map_err(|error| {
            format!(
                "cannot run swiftlint ({error}). Generated Swift is checked with .swiftlint.yml"
            )
        })?;
    let code = output.status.code();
    let stdout = std::str::from_utf8(&output.stdout)
        .map_err(|error| format!("swiftlint wrote no UTF-8: {error}"))?;
    if code != Some(0) && code != Some(2) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("swiftlint failed ({}): {stderr}", output.status));
    }
    if stdout.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(stdout.trim())
        .map_err(|error| format!("swiftlint wrote no JSON report: {error}"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{ViolationKind, introduced};

    /// A generated file may repeat a violation its source has. It may not add one.
    #[test]
    fn generated_swift_adds_no_lint_violation() {
        let kind = ViolationKind {
            rule: "force_try".to_owned(),
            reason: "Force tries should be avoided".to_owned(),
        };
        let mut source = BTreeMap::new();
        let mut source_file = BTreeMap::new();
        source_file.insert(kind.clone(), 1);
        source.insert("File.swift".to_owned(), source_file);
        assert!(introduced(&source, &source).is_empty());
        let mut output = source.clone();
        let output_file = output.get_mut("File.swift").expect("the file");
        output_file.insert(kind, 2);
        let extra = introduced(&source, &output);
        let line = extra.first().expect("a violation was added");
        assert!(line.contains("force_try"), "{line}");
        assert!(line.contains("1 more than its source"), "{line}");
    }
}
