//! TypeScript configuration, type-checking, and diagnostic attribution.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::arguments::RunnerError;
use super::process::{TOOL_TIMEOUT, require_success, run_command, text};

fn write_tsconfig(
    directory: &Path,
    modules: &[String],
    binaries: &[String],
) -> Result<PathBuf, RunnerError> {
    let mut files = modules
        .iter()
        .map(|module| format!("    \"{module}.ts\""))
        .collect::<Vec<String>>();
    files.extend(
        binaries
            .iter()
            .map(|binary| format!("    \"bin/{binary}.ts\"")),
    );
    let files = files.join(",\n");
    let content = format!(
        "{{\n  \"compilerOptions\": {{\n    \"strict\": true,\n    \"noEmit\": true,\n    \"target\": \"es2024\",\n    \"lib\": [\"es2024\"],\n    \"module\": \"nodenext\",\n    \"moduleResolution\": \"nodenext\",\n    \"noUncheckedIndexedAccess\": true,\n    \"exactOptionalPropertyTypes\": true,\n    \"verbatimModuleSyntax\": true,\n    \"allowImportingTsExtensions\": true,\n    \"skipLibCheck\": true\n  }},\n  \"files\": [\n{files}\n  ]\n}}\n"
    );
    let path = directory.join("tsconfig.json");
    fs::write(&path, content)
        .map_err(|error| RunnerError::io(format!("failed to write {}", path.display()), error))?;
    Ok(path)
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

enum DiagnosticTarget {
    Module(String),
    Binary(String),
}

fn diagnostic_target(
    line: &str,
    modules: &BTreeSet<String>,
    binaries: &BTreeSet<String>,
) -> Option<DiagnosticTarget> {
    let marker = line.find(".ts(")?;
    let path = Path::new(line.get(..marker + 3)?);
    let file = path.file_name()?.to_str()?;
    let module = file.strip_suffix(".ts")?;
    if path
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|parent| parent == "bin")
        && binaries.contains(module)
    {
        Some(DiagnosticTarget::Binary(module.to_owned()))
    } else if modules.contains(module) {
        Some(DiagnosticTarget::Module(module.to_owned()))
    } else {
        None
    }
}

/// TypeScript errors by the module they point into, and errors that point into no module.
pub(super) struct TypeCheckReport {
    pub(super) per_module: BTreeMap<String, Vec<String>>,
    pub(super) per_binary: BTreeMap<String, Vec<String>>,
    pub(super) global: Vec<String>,
}

pub(super) fn type_check(
    root: &Path,
    directory: &Path,
    modules: &[String],
    binaries: &[String],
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
    let config = write_tsconfig(directory, modules, binaries)?;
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
        match diagnostic_target(line, &module_names, &binary_names) {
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
