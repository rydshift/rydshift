//! The parity suite in `tooling/testground/` covers every fixture module and binary: each is
//! named once by a `//! Covers:` paragraph of a testground source, each name there exists, and
//! no testground module shares a name with a fixture module, as the runner finds a module named
//! on its command line by its name alone.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FIXTURES: &str = "tooling/fixtures";
const TESTGROUND: &str = "tooling/testground";
/// The directories of `tooling/fixtures/` that are no package of parity fixtures: the platform suites
/// check bindings on their platforms, apart from the parity suite.
const NOT_PACKAGES: [&str; 8] = [
    "fail",
    "crates",
    "src",
    "apple",
    "appkit",
    "browser",
    "browser_strings",
    "swiftui",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The `name` of the `[package]` of the manifest in `directory`.
fn package_name(directory: &Path) -> io::Result<Option<String>> {
    let Ok(manifest) = fs::read_to_string(directory.join("Cargo.toml")) else {
        return Ok(None);
    };
    Ok(manifest.lines().find_map(|line| {
        line.trim()
            .strip_prefix("name = \"")
            .and_then(|rest| rest.strip_suffix('"'))
            .map(str::to_owned)
    }))
}

/// The packages under `directory` (itself and each directory in it), by name.
fn packages(directory: &Path, skipped: &[&str]) -> io::Result<BTreeMap<String, PathBuf>> {
    let mut found = BTreeMap::new();
    if let Some(name) = package_name(directory)? {
        found.insert(name, directory.to_path_buf());
    }
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        let skip = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| skipped.contains(&name));
        if path.is_dir()
            && !skip
            && let Some(name) = package_name(&path)?
        {
            found.insert(name, path);
        }
    }
    Ok(found)
}

/// What a package holds that runs: `<package>::<module>` for each `pub mod` of its library and
/// `<package>::bin::<name>` for each binary.
fn targets(package: &str, directory: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    if let Ok(library) = fs::read_to_string(directory.join("src/lib.rs")) {
        found.extend(library.lines().filter_map(|line| {
            line.strip_prefix("pub mod ")
                .and_then(|rest| rest.strip_suffix(';'))
                .map(|module| format!("{package}::{module}"))
        }));
    }
    if let Ok(binaries) = fs::read_dir(directory.join("src/bin")) {
        for entry in binaries {
            let path = entry?.path();
            if let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) {
                found.push(format!("{package}::bin::{name}"));
            }
        }
    }
    Ok(found)
}

fn rust_sources(directory: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_sources(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// The names a source's `//! Covers:` line lists: from there through the doc lines that follow,
/// separated by commas, up to the first name ended by a full stop.
fn covered(source: &str) -> Vec<String> {
    let mut lines = source.lines().map(str::trim);
    let Some(first) = lines
        .by_ref()
        .find_map(|line| line.strip_prefix("//! Covers:"))
    else {
        return Vec::new();
    };
    let mut names = Vec::new();
    let texts = std::iter::once(first).chain(lines.map_while(|line| line.strip_prefix("//!")));
    for text in texts {
        for name in text
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            if let Some(last) = name.strip_suffix('.') {
                names.push(last.to_owned());
                return names;
            }
            names.push(name.to_owned());
        }
    }
    names
}

#[test]
fn the_testground_covers_every_fixture_once() -> Result<(), String> {
    let root = root();
    let fixtures =
        packages(&root.join(FIXTURES), &NOT_PACKAGES).map_err(|error| error.to_string())?;
    let mut expected = BTreeSet::new();
    let mut fixture_modules = BTreeSet::new();
    for (package, directory) in &fixtures {
        for target in targets(package, directory).map_err(|error| error.to_string())? {
            if let Some((_, module)) = target.split_once("::")
                && !module.starts_with("bin::")
            {
                fixture_modules.insert(module.to_owned());
            }
            expected.insert(target);
        }
    }
    let testground = packages(&root.join(TESTGROUND), &[]).map_err(|error| error.to_string())?;
    let mut sources = Vec::new();
    rust_sources(&root.join(TESTGROUND), &mut sources).map_err(|error| error.to_string())?;
    let mut seen: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for path in &sources {
        let source = fs::read_to_string(path).map_err(|error| error.to_string())?;
        for name in covered(&source) {
            seen.entry(name).or_default().push(path.clone());
        }
    }
    let mut problems = Vec::new();
    for name in &expected {
        match seen.get(name).map(Vec::len) {
            None => problems.push(format!("{name} is covered by no testground source")),
            Some(1) => {}
            Some(_) => problems.push(format!(
                "{name} is covered more than once: {:?}",
                seen.get(name)
            )),
        }
    }
    for (name, paths) in &seen {
        if !expected.contains(name) {
            problems.push(format!(
                "{} names {name}, which is no fixture module or binary",
                paths
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    for (package, directory) in &testground {
        for target in targets(package, directory).map_err(|error| error.to_string())? {
            if let Some((_, module)) = target.split_once("::")
                && fixture_modules.contains(module)
            {
                problems.push(format!("{target} has the name of a fixture module"));
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}
