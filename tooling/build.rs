#[path = "src/suites.rs"]
mod suites;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use suites::{SUITES, Suite};

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn is_identifier(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic())
        && characters.all(|character| character == '_' || character.is_ascii_alphanumeric())
}

fn fixture_modules(lib_source: &str, lib_path: &Path) -> io::Result<Vec<String>> {
    let mut modules = Vec::new();
    let mut seen = BTreeSet::new();

    for (line_index, line) in lib_source.lines().enumerate() {
        let trimmed = line.trim();
        let Some(remainder) = trimmed.strip_prefix("pub mod ") else {
            continue;
        };
        let Some(name) = remainder.strip_suffix(';') else {
            return Err(invalid_data(format!(
                "{}:{}: fixture module declaration must end with `;`",
                lib_path.display(),
                line_index + 1
            )));
        };
        if !is_identifier(name) {
            return Err(invalid_data(format!(
                "{}:{}: invalid fixture module name `{name}`",
                lib_path.display(),
                line_index + 1
            )));
        }
        if !seen.insert(name.to_owned()) {
            return Err(invalid_data(format!(
                "{}:{}: duplicate fixture module `{name}`",
                lib_path.display(),
                line_index + 1
            )));
        }
        modules.push(name.to_owned());
    }

    if modules.is_empty() {
        return Err(invalid_data(format!(
            "{} contains no `pub mod <name>;` fixture declarations",
            lib_path.display()
        )));
    }
    Ok(modules)
}

/// Whether an entry is an `async fn`, whose future the probe runs to its end.
#[derive(Clone, Copy)]
enum Asynchrony {
    Sync,
    Async,
}

struct FixtureEntry {
    name: String,
    asynchronous: Asynchrony,
}

fn fixture_entries(source: &str, source_path: &Path) -> io::Result<Vec<FixtureEntry>> {
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();

    for (line_index, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        let (signature, asynchronous) = match trimmed.strip_prefix("pub async fn ") {
            Some(signature) => (signature, Asynchrony::Async),
            None => match trimmed.strip_prefix("pub fn ") {
                Some(signature) => (signature, Asynchrony::Sync),
                None => continue,
            },
        };
        let Some((name, after_open)) = signature.split_once('(') else {
            continue;
        };
        let name = name.trim();
        if name != "main" && !name.starts_with("panic_case_") {
            continue;
        }
        if !is_identifier(name) {
            return Err(invalid_data(format!(
                "{}:{}: invalid fixture entry name `{name}`",
                source_path.display(),
                line_index + 1
            )));
        }
        let Some((parameters, _)) = after_open.split_once(')') else {
            return Err(invalid_data(format!(
                "{}:{}: fixture entry `{name}` must close its parameter list on the declaration line",
                source_path.display(),
                line_index + 1
            )));
        };
        if !parameters.trim().is_empty() {
            return Err(invalid_data(format!(
                "{}:{}: fixture entry `{name}` must take zero arguments",
                source_path.display(),
                line_index + 1
            )));
        }
        if !seen.insert(name.to_owned()) {
            return Err(invalid_data(format!(
                "{}:{}: duplicate fixture entry `{name}`",
                source_path.display(),
                line_index + 1
            )));
        }
        entries.push(FixtureEntry {
            name: name.to_owned(),
            asynchronous,
        });
    }

    if !seen.contains("main") {
        return Err(invalid_data(format!(
            "{} must define `pub fn main()` or `pub async fn main()`",
            source_path.display()
        )));
    }
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    entries.sort_by_key(|entry| if entry.name == "main" { 0 } else { 1 });
    Ok(entries)
}

/// The probe's entries for one suite, as rows of the dispatch table. `owners` records which
/// suite each module belongs to: a module name selects one fixture across every suite.
fn suite_dispatch(
    suite: &Suite,
    workspace_root: &Path,
    owners: &mut BTreeMap<String, &'static str>,
) -> io::Result<String> {
    let fixtures_root = workspace_root.join(suite.directory);
    let lib_path = fixtures_root.join("src/lib.rs");
    println!("cargo:rerun-if-changed={}", lib_path.display());
    let lib_source = fs::read_to_string(&lib_path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to read {}: {error}", lib_path.display()),
        )
    })?;
    let mut generated = String::new();
    for module in fixture_modules(&lib_source, &lib_path)? {
        if let Some(owner) = owners.insert(module.clone(), suite.package) {
            return Err(invalid_data(format!(
                "{}: fixture module `{module}` is also a module of `{owner}`",
                lib_path.display()
            )));
        }
        let source_path = fixtures_root.join("src").join(format!("{module}.rs"));
        println!("cargo:rerun-if-changed={}", source_path.display());
        let source = fs::read_to_string(&source_path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("failed to read {}: {error}", source_path.display()),
            )
        })?;
        for entry in fixture_entries(&source, &source_path)? {
            let name = &entry.name;
            let path = format!("{package}::{module}::{name}", package = suite.package);
            let run = match entry.asynchronous {
                Asynchrony::Sync => path,
                Asynchrony::Async => format!("|| block_on({path}())"),
            };
            generated.push_str(&format!(
                "    Entry {{ package: \"{package}\", module: \"{module}\", name: \"{name}\", run: {run} }},\n",
                package = suite.package
            ));
        }
    }
    Ok(generated)
}

fn generate_dispatch(workspace_root: &Path, output_path: &Path) -> io::Result<()> {
    let mut generated = String::from("const ENTRIES: &[Entry] = &[\n");
    let mut owners = BTreeMap::new();
    for suite in SUITES {
        generated.push_str(&suite_dispatch(suite, workspace_root, &mut owners)?);
    }
    generated.push_str("];\n");
    fs::write(output_path, generated).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to write {}: {error}", output_path.display()),
        )
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_directory = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let workspace_root = manifest_directory.join("..");
    let output_directory = PathBuf::from(env::var("OUT_DIR")?);
    println!("cargo:rerun-if-changed=src/suites.rs");
    generate_dispatch(
        &workspace_root,
        &output_directory.join("fixture_dispatch.rs"),
    )?;
    Ok(())
}
