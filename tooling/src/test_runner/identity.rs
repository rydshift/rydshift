//! A package with nothing that needs an island generates the same files whether or not the
//! build opted in to WebAssembly.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::arguments::RunnerError;
use super::process::{BUILD_TIMEOUT, process_failure, remove_directory, run_command};
use super::suites::Suite;
use super::typecheck::TSCONFIG;

/// Every file under `directory`, by its path from there.
fn files(directory: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, RunnerError> {
    let mut found = BTreeMap::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        let listing = fs::read_dir(&current).map_err(|error| {
            RunnerError::io(format!("failed to list {}", current.display()), error)
        })?;
        for entry in listing {
            let path = entry
                .map_err(|error| {
                    RunnerError::io(format!("failed to list {}", current.display()), error)
                })?
                .path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let content = fs::read(&path).map_err(|error| {
                RunnerError::io(format!("failed to read {}", path.display()), error)
            })?;
            let relative = path.strip_prefix(directory).unwrap_or(&path).to_path_buf();
            found.insert(relative, content);
        }
    }
    Ok(found)
}

/// How the two sets of generated files differ, or `None` when they are the same.
fn difference(
    plain: &BTreeMap<PathBuf, Vec<u8>>,
    opted: &BTreeMap<PathBuf, Vec<u8>>,
) -> Option<String> {
    for (path, content) in plain {
        match opted.get(path) {
            None => return Some(format!("{} is not written with --wasm", path.display())),
            Some(other) if other != content => {
                return Some(format!("{} differs with --wasm", path.display()));
            }
            Some(_) => {}
        }
    }
    opted
        .keys()
        .find(|path| !plain.contains_key(*path))
        .map(|path| format!("{} is written only with --wasm", path.display()))
}

/// Builds `suite` again with `--wasm` and compares the result with the build in
/// `plain_directory`. Returns what differs, if anything does.
pub(super) fn check_wasm_identity(
    suite: &Suite,
    root: &Path,
    rydshift: &Path,
    plain_directory: &Path,
    verbose: bool,
) -> Result<Option<String>, RunnerError> {
    let opted_directory = root
        .join("target")
        .join(format!("rydshift-{}-wasm", suite.package));
    remove_directory(&opted_directory)?;
    let mut command = Command::new(rydshift);
    command
        .arg("build")
        .arg("--manifest-path")
        .arg(Path::new(suite.directory).join("Cargo.toml"))
        .arg("--wasm")
        .arg("--out")
        .arg(&opted_directory);
    let build = run_command(command, root, BUILD_TIMEOUT, verbose)?;
    if !build.status.success() || build.timed_out {
        return Ok(Some(format!(
            "the build of `{}` with --wasm failed\n{}",
            suite.package,
            process_failure(&build)
        )));
    }
    let mut plain = files(plain_directory)?;
    // The runner's own file, which the compiler did not write.
    plain.remove(Path::new(TSCONFIG));
    Ok(difference(&plain, &files(&opted_directory)?)
        .map(|problem| format!("`{}` built with --wasm: {problem}", suite.package)))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::difference;

    fn tree(entries: &[(&str, &str)]) -> BTreeMap<PathBuf, Vec<u8>> {
        entries
            .iter()
            .map(|(path, content)| (PathBuf::from(path), content.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn identical_trees_do_not_differ() {
        let files = tree(&[("index.ts", "export {};"), ("bin/tool.ts", "run();")]);
        assert_eq!(difference(&files, &files), None);
    }

    #[test]
    fn a_changed_file_is_named() {
        let plain = tree(&[("index.ts", "export {};")]);
        let opted = tree(&[("index.ts", "export { island };")]);
        assert_eq!(
            difference(&plain, &opted),
            Some("index.ts differs with --wasm".to_owned())
        );
    }

    #[test]
    fn a_file_on_one_side_only_is_named() {
        let plain = tree(&[("index.ts", "export {};")]);
        let opted = tree(&[("index.ts", "export {};"), ("fixtures.wasm", "")]);
        assert_eq!(
            difference(&plain, &opted),
            Some("fixtures.wasm is written only with --wasm".to_owned())
        );
        assert_eq!(
            difference(&opted, &plain),
            Some("fixtures.wasm is not written with --wasm".to_owned())
        );
    }
}
