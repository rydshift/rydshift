//! A package with nothing that needs an island generates the same files whether or not the
//! build opted in to WebAssembly, except that a build with it calls the runtime's kernels where
//! one without calls the port they stand in for.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::arguments::RunnerError;
use super::process::{
    BACK_END, BUILD_TIMEOUT, Compiler, process_failure, remove_directory, run_command,
};
use super::suites::Suite;
use super::typecheck::TSCONFIG;
use super::written::files;

/// How a module that calls a kernel imports the runtime's kernels.
const KERNELS_IMPORT: &str = "import { Kernels } from \"@rydshift/mirror/kernels\";";
/// How a module's import of the runtime's values ends.
const RUNTIME_IMPORT: &str = " } from \"@rydshift/mirror\";";
/// The runtime's namespaces whose functions the kernels stand in for.
const PORTS: [&str; 2] = ["F32", "F64"];

/// `opted` with each kernel it calls written as the port's function the build without
/// WebAssembly calls in its place: `Kernels.f32Powf` as `F32.powf`.
fn ported(opted: &str) -> String {
    let mut written = String::new();
    let mut rest = opted;
    while let Some((before, after)) = rest.split_once("Kernels.f") {
        written.push_str(before);
        let (width, named) = after.split_at(
            after
                .find(|character: char| !character.is_ascii_digit())
                .unwrap_or(after.len()),
        );
        let (name, tail) = named.split_at(
            named
                .find(|character: char| !character.is_ascii_alphanumeric())
                .unwrap_or(named.len()),
        );
        let mut characters = name.chars();
        written.push('F');
        written.push_str(width);
        written.push('.');
        written.extend(characters.next().map(|first| first.to_ascii_lowercase()));
        written.push_str(characters.as_str());
        rest = tail;
    }
    written.push_str(rest);
    written
}

/// A module's lines but its import of the runtime's values and of its kernels, and the values
/// that import names.
fn split_imports(code: &str) -> (Vec<&str>, BTreeSet<&str>) {
    let mut values = BTreeSet::new();
    let mut lines = Vec::new();
    for line in code.lines() {
        if line == KERNELS_IMPORT {
            continue;
        }
        match line
            .strip_prefix("import { ")
            .and_then(|names| names.strip_suffix(RUNTIME_IMPORT))
        {
            Some(names) => values.extend(names.split(", ")),
            None => lines.push(line),
        }
    }
    (lines, values)
}

/// Whether `opted`, a module built with WebAssembly, is `plain` but for the kernels it calls in
/// place of the port's functions, and for the namespaces of the port that leaves unimported.
fn same_but_kernels(plain: &str, opted: &str) -> bool {
    let ported = ported(opted);
    let (plain_lines, plain_values) = split_imports(plain);
    let (opted_lines, opted_values) = split_imports(&ported);
    plain_lines == opted_lines
        && opted_values.is_subset(&plain_values)
        && plain_values
            .difference(&opted_values)
            .all(|value| PORTS.contains(value))
}

/// Whether two generated files are the same, a module built with WebAssembly but for its
/// kernels.
fn same_file(plain: &[u8], opted: &[u8]) -> bool {
    if plain == opted {
        return true;
    }
    match (std::str::from_utf8(plain), std::str::from_utf8(opted)) {
        (Ok(plain), Ok(opted)) => same_but_kernels(plain, opted),
        (Err(_), _) | (_, Err(_)) => false,
    }
}

/// How the two sets of generated files differ, or `None` when they are the same.
fn difference(
    plain: &BTreeMap<PathBuf, Vec<u8>>,
    opted: &BTreeMap<PathBuf, Vec<u8>>,
) -> Option<String> {
    for (path, content) in plain {
        match opted.get(path) {
            None => return Some(format!("{} is not written with --islands", path.display())),
            Some(other) if !same_file(content, other) => {
                return Some(format!("{} differs with --islands", path.display()));
            }
            Some(_) => {}
        }
    }
    opted
        .keys()
        .find(|path| !plain.contains_key(*path))
        .map(|path| format!("{} is written only with --islands", path.display()))
}

/// Builds `suite` again with `--islands` and compares the result with the build in
/// `plain_directory`. Returns what differs, if anything does.
pub(super) fn check_wasm_identity(
    suite: &Suite,
    root: &Path,
    rydshift: &Compiler,
    plain_directory: &Path,
    verbose: bool,
) -> Result<Option<String>, RunnerError> {
    let opted_directory = root
        .join("target")
        .join(format!("rydshift-{}-wasm", suite.package));
    remove_directory(&opted_directory)?;
    let mut command = rydshift.command();
    command
        .arg("build")
        .args(BACK_END)
        .arg("--manifest-path")
        .arg(Path::new(suite.directory).join("Cargo.toml"))
        .arg("--islands")
        .arg("--out")
        .arg(&opted_directory);
    let build = run_command(command, root, BUILD_TIMEOUT, verbose)?;
    if !build.status.success() || build.timed_out {
        return Ok(Some(format!(
            "the build of `{}` with --islands failed\n{}",
            suite.package,
            process_failure(&build)
        )));
    }
    let mut plain = files(plain_directory)?;
    // The runner's own file, which the compiler did not write.
    plain.remove(Path::new(TSCONFIG));
    Ok(difference(&plain, &files(&opted_directory)?)
        .map(|problem| format!("`{}` built with --islands: {problem}", suite.package)))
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
            Some("index.ts differs with --islands".to_owned())
        );
    }

    #[test]
    fn a_kernel_called_in_place_of_the_port_is_no_difference() {
        let plain = tree(&[(
            "index.ts",
            "import { F32, print } from \"@rydshift/mirror\";\nprint(F32.powf(x, y), F32.expM1(x));\n",
        )]);
        let opted = tree(&[(
            "index.ts",
            "import { print } from \"@rydshift/mirror\";\nimport { Kernels } from \"@rydshift/mirror/kernels\";\nprint(Kernels.f32Powf(x, y), Kernels.f32ExpM1(x));\n",
        )]);
        assert_eq!(difference(&plain, &opted), None);
    }

    #[test]
    fn a_kernel_does_not_excuse_another_difference() {
        let plain = tree(&[(
            "index.ts",
            "import { F32, print } from \"@rydshift/mirror\";\nprint(F32.powf(x, y));\n",
        )]);
        let opted = tree(&[(
            "index.ts",
            "import { print } from \"@rydshift/mirror\";\nimport { Kernels } from \"@rydshift/mirror/kernels\";\nprint(Kernels.f32Powf(y, x));\n",
        )]);
        assert_eq!(
            difference(&plain, &opted),
            Some("index.ts differs with --islands".to_owned())
        );
        let unimported = tree(&[(
            "index.ts",
            "import { F32 } from \"@rydshift/mirror\";\nprint(F32.powf(x, y));\n",
        )]);
        assert_eq!(
            difference(&plain, &unimported),
            Some("index.ts differs with --islands".to_owned())
        );
    }

    #[test]
    fn a_file_on_one_side_only_is_named() {
        let plain = tree(&[("index.ts", "export {};")]);
        let opted = tree(&[("index.ts", "export {};"), ("fixtures.wasm", "")]);
        assert_eq!(
            difference(&plain, &opted),
            Some("fixtures.wasm is written only with --islands".to_owned())
        );
        assert_eq!(
            difference(&opted, &plain),
            Some("fixtures.wasm is not written with --islands".to_owned())
        );
    }
}
