//! The type-check of a build's output, by TypeScript 7 with `strict`, `noUncheckedIndexedAccess`
//! and `exactOptionalPropertyTypes`, against the language's own library and nothing of a
//! platform, and what each error is attributed to.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rydshift_ir::plugin::conformance::{Arguments, CheckReport};

use super::packages::{Read, resolutions};
use super::{SUPPORT, description};

/// The configuration written beside the generated files.
const TSCONFIG: &str = "tsconfig.json";
/// The library root's file, which no fixture module imports and which is checked for itself.
const ROOT_MODULE: &str = "index.ts";
/// The TypeScript the output is checked by.
const TSC: [&str; 3] = ["run", "-A", "npm:typescript@7.0.2/tsc"];

/// Runs `command` in `root` to its end. The runner bounds how long the conformance command
/// runs, so this waits as long as the command takes.
fn ran(mut command: Command, root: &Path) -> Result<Output, String> {
    command
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run {command:?}: {error}"))
}

/// Builds the runtime the output imports, from `mirror/typescript`.
pub(super) fn build_runtime(root: &Path) -> Result<(), String> {
    let mut command = Command::new("deno");
    command.args(TSC).args(["-p", "mirror/typescript"]);
    let output = ran(command, root)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "the runtime's build failed with {}\n{}{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

/// The worker modules under `directory`, relative to `root`: `<module>.worker.<function>.ts`.
fn worker_modules(root: &Path, directory: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    let mut found = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|error| format!("cannot read {}: {error}", directory.display()))?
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

fn write_tsconfig(arguments: &Arguments, directory: &Path) -> Result<PathBuf, String> {
    let root = arguments.root()?;
    let layout = description().layout;
    let mut files: Vec<String> = arguments
        .modules
        .iter()
        .map(|module| {
            format!(
                "    \"{}\"",
                layout.module_file(Path::new(""), module).display()
            )
        })
        .collect();
    files.extend(arguments.binaries.iter().map(|binary| {
        format!(
            "    \"{}\"",
            layout.binary_file(Path::new(""), binary).display()
        )
    }));
    if directory.join(ROOT_MODULE).is_file() {
        files.push(format!("    \"{ROOT_MODULE}\""));
    }
    // The module a worker loads is beside the module of its function, and nothing imports it.
    for worker in worker_modules(directory, directory)? {
        files.push(format!("    \"{}\"", worker.display()));
    }
    files.push(format!(
        "    \"{}\"",
        root.join(SUPPORT).join("globals.d.ts").display()
    ));
    let files = files.join(",\n");
    // A published package the code imports is the file its specifier names.
    let resolved = resolutions(arguments, &Read::Types)?;
    let paths = if resolved.is_empty() {
        String::new()
    } else {
        let entries: Vec<String> = resolved
            .iter()
            .map(|(specifier, file)| format!("      \"{specifier}\": [\"{}\"]", file.display()))
            .collect();
        format!("    \"paths\": {{\n{}\n    }},\n", entries.join(",\n"))
    };
    let content = format!(
        "{{\n  \"compilerOptions\": {{\n{paths}    \"strict\": true,\n    \"noEmit\": true,\n    \"target\": \"es2024\",\n    \"lib\": [\"es2024\"],\n    \"module\": \"nodenext\",\n    \"moduleResolution\": \"nodenext\",\n    \"noUncheckedIndexedAccess\": true,\n    \"exactOptionalPropertyTypes\": true,\n    \"verbatimModuleSyntax\": true,\n    \"allowImportingTsExtensions\": true,\n    \"skipLibCheck\": true\n  }},\n  \"files\": [\n{files}\n  ]\n}}\n"
    );
    let path = directory.join(TSCONFIG);
    std::fs::write(&path, content)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    Ok(path)
}

/// Links the runtime into the root's `node_modules`, where the output imports it from.
fn ensure_runtime_link(root: &Path) -> Result<(), String> {
    let link = root.join("node_modules/@rydshift/mirror");
    if link.exists() {
        return Ok(());
    }
    let mut command = Command::new("deno");
    command.arg("install");
    let output = ran(command, root)?;
    if !output.status.success() {
        return Err(format!(
            "deno install failed with {}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    if link.exists() {
        Ok(())
    } else {
        Err(format!(
            "deno install succeeded but {} is missing",
            link.display()
        ))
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

/// Type-checks the modules and binaries `arguments` names, under `--out`.
pub(super) fn check(arguments: &Arguments) -> Result<CheckReport, String> {
    let root = arguments.root()?;
    let out = arguments
        .out
        .as_deref()
        .ok_or_else(|| "--out is required".to_owned())?;
    let mut report = CheckReport {
        per_module: arguments
            .modules
            .iter()
            .map(|module| (module.clone(), Vec::new()))
            .collect(),
        per_binary: arguments
            .binaries
            .iter()
            .map(|binary| (binary.clone(), Vec::new()))
            .collect(),
        global: Vec::new(),
    };
    if arguments.modules.is_empty() && arguments.binaries.is_empty() {
        return Ok(report);
    }
    ensure_runtime_link(root)?;
    let directory = out.strip_prefix(root).unwrap_or(out);
    let config = write_tsconfig(arguments, &root.join(directory))?;
    let mut command = Command::new("deno");
    command.args(TSC).arg("-p").arg(config);
    let output = ran(command, root)?;
    if output.status.success() {
        return Ok(report);
    }
    let mut diagnostics = String::from_utf8_lossy(&output.stdout).into_owned();
    diagnostics.push_str(&String::from_utf8_lossy(&output.stderr));
    let modules: BTreeSet<String> = arguments.modules.iter().cloned().collect();
    let binaries: BTreeSet<String> = arguments.binaries.iter().cloned().collect();
    for line in diagnostics.lines().filter(|line| line.contains("error TS")) {
        match diagnostic_target(line, root, directory, &modules, &binaries) {
            Some(DiagnosticTarget::Module(module)) => {
                push(&mut report.per_module, &module, line);
            }
            Some(DiagnosticTarget::Binary(binary)) => {
                push(&mut report.per_binary, &binary, line);
            }
            None => report.global.push(line.to_owned()),
        }
    }
    let attributed = report.per_module.values().any(|errors| !errors.is_empty())
        || report.per_binary.values().any(|errors| !errors.is_empty());
    if !attributed && report.global.is_empty() {
        report.global.push(format!(
            "TypeScript type-check failed with {}\n{diagnostics}",
            output.status
        ));
    }
    Ok(report)
}

fn push(errors: &mut BTreeMap<String, Vec<String>>, name: &str, line: &str) {
    if let Some(errors) = errors.get_mut(name) {
        errors.push(line.to_owned());
    }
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
            Path::new("target/conformance/typescript/fixtures"),
            &modules,
            &binaries,
        )
    }

    #[test]
    fn a_diagnostic_belongs_to_the_fixture_its_path_starts_with() {
        let module = Some(DiagnosticTarget::Module("program_modules".to_owned()));
        assert_eq!(
            target(
                "target/conformance/typescript/fixtures/program_modules.ts(3,5): error TS2322: no"
            ),
            module
        );
        // A nested module belongs to the fixture that holds it, not to one that shares its name.
        assert_eq!(
            target(
                "target/conformance/typescript/fixtures/program_modules/model.ts(3,5): error TS2322: no"
            ),
            module
        );
        assert_eq!(
            target(
                "/work/target/conformance/typescript/fixtures/program_modules/model.ts(1,1): error TS1: no"
            ),
            module
        );
    }

    #[test]
    fn a_binary_owns_its_file_and_its_modules() {
        let binary = Some(DiagnosticTarget::Binary("tool".to_owned()));
        assert_eq!(
            target("target/conformance/typescript/fixtures/bin/tool.ts(1,1): error TS1: no"),
            binary
        );
        assert_eq!(
            target(
                "target/conformance/typescript/fixtures/bin/tool/parsing.ts(1,1): error TS1: no"
            ),
            binary
        );
    }

    #[test]
    fn a_file_of_no_fixture_has_no_target() {
        assert_eq!(
            target("target/conformance/typescript/fixtures/index.ts(1,1): error TS1: no"),
            None
        );
        assert_eq!(
            target("mirror/typescript/dist/index.d.ts(1,1): error TS1: no"),
            None
        );
        assert_eq!(target("error TS5083: Cannot read file"), None);
    }
}
