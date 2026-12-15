#[path = "src/fixture_modules.rs"]
mod fixture_modules;
#[path = "src/suites.rs"]
mod suites;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use fixture_modules::{fixture_modules, invalid_data, is_identifier};
use rydshift_ir::facility::Facility;
use suites::{Run, SUITES, Suite};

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

/// The entry a module re-exports by a `pub use` of its own, as `pub use inner::main;`.
fn reexported_entry(line: &str) -> Option<&str> {
    let path = line.strip_prefix("pub use ")?.strip_suffix(';')?;
    let (_, name) = path.rsplit_once("::")?;
    (name == "main" || name.starts_with("panic_case_")).then_some(name)
}

/// Whether the function `name` the source declares is an `async fn`.
fn asynchrony_of(name: &str, source: &str) -> Asynchrony {
    let declaration = format!("pub async fn {name}(");
    if source
        .lines()
        .any(|line| line.trim_start().starts_with(&declaration))
    {
        Asynchrony::Async
    } else {
        Asynchrony::Sync
    }
}

fn fixture_entries(source: &str, source_path: &Path) -> io::Result<Vec<FixtureEntry>> {
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();

    for (line_number, line) in (1_usize..).zip(source.lines()) {
        let trimmed = line.trim_start();
        if let Some(name) = reexported_entry(line) {
            if seen.insert(name.to_owned()) {
                let asynchronous = asynchrony_of(name, source);
                entries.push(FixtureEntry {
                    name: name.to_owned(),
                    asynchronous,
                });
            }
            continue;
        }
        if line.len() != trimmed.len() {
            continue;
        }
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
                line_number
            )));
        }
        let Some((parameters, _)) = after_open.split_once(')') else {
            return Err(invalid_data(format!(
                "{}:{}: fixture entry `{name}` must close its parameter list on the declaration line",
                source_path.display(),
                line_number
            )));
        };
        if !parameters.trim().is_empty() {
            return Err(invalid_data(format!(
                "{}:{}: fixture entry `{name}` must take zero arguments",
                source_path.display(),
                line_number
            )));
        }
        if !seen.insert(name.to_owned()) {
            return Err(invalid_data(format!(
                "{}:{}: duplicate fixture entry `{name}`",
                source_path.display(),
                line_number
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

/// Whether the host the probe runs on has `facility`, as Rust's library reaches it there.
fn host_has(facility: Facility) -> bool {
    match facility {
        Facility::FileLocks => cfg!(any(unix, windows)),
        Facility::ChildSetup => cfg!(unix),
    }
}

fn generate_dispatch(workspace_root: &Path, output_path: &Path) -> io::Result<()> {
    let mut generated = String::from("const ENTRIES: &[Entry] = &[\n");
    let mut owners = BTreeMap::new();
    for suite in SUITES.iter().filter(|suite| suite.run == Run::Compared) {
        // What runs natively calls no platform: a suite of a platform's bindings is never
        // compared with a native run.
        if suite.platform.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "`{}` calls a platform, and is compared with a native run",
                    suite.package
                ),
            ));
        }
        // A suite of needs is built only by a back end that expresses them, which sets nothing of
        // it aside: an opt-in to islands would hold it to nothing.
        let opted_in = || {
            fs::read_to_string(workspace_root.join(suite.directory).join("rydshift.toml"))
                .is_ok_and(|settings| {
                    settings.lines().any(|line| {
                        line.trim()
                            .strip_prefix("islands")
                            .is_some_and(|rest| rest.trim_start().starts_with('='))
                    })
                })
        };
        if !suite.needs.is_empty() && opted_in() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "`{}` names needs a back end must express, and opts in to islands",
                    suite.package
                ),
            ));
        }
        // The native run is the reference, which calls each facility of a suite on the host.
        if let Some(facility) = suite
            .facilities
            .iter()
            .find(|facility| !host_has(**facility))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "`{}` calls {facility:?}, which the host its native run is compared on has none of",
                    suite.package
                ),
            ));
        }
        // A back end's decision a suite names is one its settings set: otherwise a back end that
        // does not declare it is spared the suite for nothing.
        let settings_path = workspace_root.join(suite.directory).join("rydshift.toml");
        let settings = if suite.decides.is_empty() {
            String::new()
        } else {
            fs::read_to_string(&settings_path).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("failed to read {}: {error}", settings_path.display()),
                )
            })?
        };
        if let Some(key) = suite.decides.iter().find(|key| {
            !settings.lines().any(|line| {
                line.trim()
                    .strip_prefix(**key)
                    .is_some_and(|rest| rest.trim_start().starts_with('='))
            })
        }) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "`{}` names the decision `{key}`, which {} does not set",
                    suite.package,
                    settings_path.display()
                ),
            ));
        }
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
    let workspace_root = manifest_directory.join("../..");
    let output_directory = PathBuf::from(env::var("OUT_DIR")?);
    println!("cargo:rerun-if-changed=src/suites.rs");
    generate_dispatch(
        &workspace_root,
        &output_directory.join("fixture_dispatch.rs"),
    )?;
    Ok(())
}
