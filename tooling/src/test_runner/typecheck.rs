//! TypeScript configuration, type-checking, and diagnostic attribution.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::arguments::RunnerError;
use super::layout::module_file;
use super::process::{TOOL_TIMEOUT, require_success, run_command, text};

/// The configuration the runner writes beside the generated files.
pub(super) const TSCONFIG: &str = "tsconfig.json";
/// The library root's file, which no fixture module imports and which is checked for itself.
const ROOT_MODULE: &str = "index.ts";
/// The globals generated code names, declared for a check against no platform's library.
const GLOBALS: &str = "tooling/generated-globals.d.ts";

fn write_tsconfig(
    root: &Path,
    directory: &Path,
    modules: &[String],
    binaries: &[String],
    resolutions: &BTreeMap<String, PathBuf>,
) -> Result<PathBuf, RunnerError> {
    let mut files = modules
        .iter()
        .map(|module| format!("    \"{}\"", module_file(Path::new(""), module).display()))
        .collect::<Vec<String>>();
    files.extend(
        binaries
            .iter()
            .map(|binary| format!("    \"bin/{binary}.ts\"")),
    );
    if directory.join(ROOT_MODULE).is_file() {
        files.push(format!("    \"{ROOT_MODULE}\""));
    }
    // The module a worker loads is beside the module of its function, and nothing imports it.
    for worker in worker_modules(directory, directory)? {
        files.push(format!("    \"{}\"", worker.display()));
    }
    files.push(format!("    \"{}\"", root.join(GLOBALS).display()));
    let files = files.join(",\n");
    // A published package the code imports is the file its specifier names.
    let paths = if resolutions.is_empty() {
        String::new()
    } else {
        let entries: Vec<String> = resolutions
            .iter()
            .map(|(specifier, file)| format!("      \"{specifier}\": [\"{}\"]", file.display()))
            .collect();
        format!("    \"paths\": {{\n{}\n    }},\n", entries.join(",\n"))
    };
    let content = format!(
        "{{\n  \"compilerOptions\": {{\n{paths}    \"strict\": true,\n    \"noEmit\": true,\n    \"target\": \"es2024\",\n    \"lib\": [\"es2024\"],\n    \"module\": \"nodenext\",\n    \"moduleResolution\": \"nodenext\",\n    \"noUncheckedIndexedAccess\": true,\n    \"exactOptionalPropertyTypes\": true,\n    \"verbatimModuleSyntax\": true,\n    \"allowImportingTsExtensions\": true,\n    \"skipLibCheck\": true\n  }},\n  \"files\": [\n{files}\n  ]\n}}\n"
    );
    let path = directory.join(TSCONFIG);
    fs::write(&path, content)
        .map_err(|error| RunnerError::io(format!("failed to write {}", path.display()), error))?;
    Ok(path)
}

/// The worker modules under `directory`, relative to `root`: `<module>.worker.<function>.ts`.
fn worker_modules(root: &Path, directory: &Path) -> Result<Vec<PathBuf>, RunnerError> {
    let entries = fs::read_dir(directory).map_err(|error| {
        RunnerError::io(format!("failed to read {}", directory.display()), error)
    })?;
    let mut found = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|error| {
                RunnerError::io(format!("failed to read {}", directory.display()), error)
            })?
            .path();
        if path.is_dir() {
            found.extend(worker_modules(root, &path)?);
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.contains(".worker.") && name.ends_with(".ts"))
            && let Ok(relative) = path.strip_prefix(root)
        {
            found.push(relative.to_path_buf());
        }
    }
    found.sort();
    Ok(found)
}

fn ensure_mirror_link(root: &Path, verbose: bool) -> Result<(), RunnerError> {
    let link = root.join("node_modules/@rydshift/mirror");
    if link.exists() {
        return Ok(());
    }
    let mut command = Command::new("deno");
    command.arg("install");
    require_success(
        "deno install",
        run_command(command, root, TOOL_TIMEOUT, verbose)?,
    )?;
    if link.exists() {
        Ok(())
    } else {
        Err(RunnerError::Message(format!(
            "deno install succeeded but {} is missing",
            link.display()
        )))
    }
}

#[derive(Debug, PartialEq, Eq)]
enum DiagnosticTarget {
    Module(String),
    Binary(String),
}

/// The fixture a TypeScript diagnostic belongs to: the module or binary whose file, or whose
/// directory of nested modules, the diagnostic's path starts with under the output directory.
fn diagnostic_target(
    line: &str,
    root: &Path,
    directory: &Path,
    modules: &BTreeSet<String>,
    binaries: &BTreeSet<String>,
) -> Option<DiagnosticTarget> {
    let marker = line.find(".ts(")?;
    let path = Path::new(line.get(..marker.checked_add(".ts".len())?)?);
    let mut components = path
        .strip_prefix(directory)
        .or_else(|_| path.strip_prefix(root.join(directory)))
        .ok()?
        .components()
        .map(|component| Path::new(component.as_os_str()).file_stem());
    let first = components.next()??.to_str()?;
    if first == "bin" {
        let binary = components.next()??.to_str()?;
        binaries
            .contains(binary)
            .then(|| DiagnosticTarget::Binary(binary.to_owned()))
    } else {
        modules
            .contains(first)
            .then(|| DiagnosticTarget::Module(first.to_owned()))
    }
}

/// TypeScript errors by the module they point into, and errors that point into no module.
pub(super) struct TypeCheckReport {
    pub(super) per_module: BTreeMap<String, Vec<String>>,
    pub(super) per_binary: BTreeMap<String, Vec<String>>,
    pub(super) global: Vec<String>,
}

/// Type-checks the generated modules and binaries in `directory`, which is relative to `root`
/// as the compiler reports its paths.
pub(super) fn type_check(
    root: &Path,
    directory: &Path,
    modules: &[String],
    binaries: &[String],
    resolutions: &BTreeMap<String, PathBuf>,
    verbose: bool,
) -> Result<TypeCheckReport, RunnerError> {
    let mut attributed: BTreeMap<String, Vec<String>> = modules
        .iter()
        .map(|module| (module.clone(), Vec::new()))
        .collect();
    let mut binary_errors: BTreeMap<String, Vec<String>> = binaries
        .iter()
        .map(|binary| (binary.clone(), Vec::new()))
        .collect();
    if modules.is_empty() && binaries.is_empty() {
        return Ok(TypeCheckReport {
            per_module: attributed,
            per_binary: binary_errors,
            global: Vec::new(),
        });
    }
    ensure_mirror_link(root, verbose)?;
    let config = write_tsconfig(root, &root.join(directory), modules, binaries, resolutions)?;
    let mut command = Command::new("deno");
    command.args(["run", "-A", "npm:typescript@7.0.2/tsc", "-p"]);
    command.arg(config);
    let output = run_command(command, root, TOOL_TIMEOUT, verbose)?;
    if output.status.success() && !output.timed_out {
        return Ok(TypeCheckReport {
            per_module: attributed,
            per_binary: binary_errors,
            global: Vec::new(),
        });
    }
    let mut diagnostics = text(&output.stdout);
    diagnostics.push_str(&text(&output.stderr));
    let module_names: BTreeSet<String> = modules.iter().cloned().collect();
    let binary_names: BTreeSet<String> = binaries.iter().cloned().collect();
    let mut global = Vec::new();
    for line in diagnostics.lines().filter(|line| line.contains("error TS")) {
        match diagnostic_target(line, root, directory, &module_names, &binary_names) {
            Some(DiagnosticTarget::Module(module)) => {
                if let Some(errors) = attributed.get_mut(&module) {
                    errors.push(line.to_owned());
                }
            }
            Some(DiagnosticTarget::Binary(binary)) => {
                if let Some(errors) = binary_errors.get_mut(&binary) {
                    errors.push(line.to_owned());
                }
            }
            None => global.push(line.to_owned()),
        }
    }
    if output.timed_out {
        global.push("TypeScript type-check timed out".to_owned());
    }
    if attributed.values().all(Vec::is_empty)
        && binary_errors.values().all(Vec::is_empty)
        && global.is_empty()
    {
        global.push(format!(
            "TypeScript type-check failed with {}\n{diagnostics}",
            output.status
        ));
    }
    Ok(TypeCheckReport {
        per_module: attributed,
        per_binary: binary_errors,
        global,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::{DiagnosticTarget, diagnostic_target};

    fn target(line: &str) -> Option<DiagnosticTarget> {
        let modules = BTreeSet::from(["program_modules".to_owned(), "model".to_owned()]);
        let binaries = BTreeSet::from(["tool".to_owned()]);
        diagnostic_target(
            line,
            Path::new("/work"),
            Path::new("target/rydshift-fixtures"),
            &modules,
            &binaries,
        )
    }

    #[test]
    fn a_diagnostic_belongs_to_the_fixture_its_path_starts_with() {
        let module = Some(DiagnosticTarget::Module("program_modules".to_owned()));
        assert_eq!(
            target("target/rydshift-fixtures/program_modules.ts(3,5): error TS2322: no"),
            module
        );
        // A nested module belongs to the fixture that holds it, not to one that shares its name.
        assert_eq!(
            target("target/rydshift-fixtures/program_modules/model.ts(3,5): error TS2322: no"),
            module
        );
        assert_eq!(
            target("/work/target/rydshift-fixtures/program_modules/model.ts(1,1): error TS1: no"),
            module
        );
    }

    #[test]
    fn a_binary_owns_its_file_and_its_modules() {
        let binary = Some(DiagnosticTarget::Binary("tool".to_owned()));
        assert_eq!(
            target("target/rydshift-fixtures/bin/tool.ts(1,1): error TS1: no"),
            binary
        );
        assert_eq!(
            target("target/rydshift-fixtures/bin/tool/parsing.ts(1,1): error TS1: no"),
            binary
        );
    }

    #[test]
    fn a_file_of_no_fixture_has_no_target() {
        assert_eq!(
            target("target/rydshift-fixtures/index.ts(1,1): error TS1: no"),
            None
        );
        assert_eq!(
            target("mirror/typescript/dist/index.d.ts(1,1): error TS1: no"),
            None
        );
        assert_eq!(target("error TS5083: Cannot read file"), None);
    }
}
