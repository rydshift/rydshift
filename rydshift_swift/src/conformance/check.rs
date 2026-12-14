//! The check of a build's output: its library compiled as a Swift module, the entries the
//! runner names compiled into one program that runs each by name, and each binary into a
//! program of its own. What `swiftc` reports is attributed to the module or binary it is in.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use rydshift_ir::plugin::conformance::{Arguments, CheckReport, required};

use super::dependencies::dependencies;
use super::islands::{Islands, binary_archive, library_archive, link};
use super::platform::Checked;
use super::toolchain::{Compilation, RUNTIME_PRODUCTS, RuntimePackage, runtime, swiftc};
use super::{build_directory, description};
use crate::entry::STD_LOCATIONS;
use crate::paths::{EXTENSION, ROOT};

/// The oldest version of macOS the runtime supports.
const MACOS_BASELINE: &str = "15.0";

/// The program that runs one entry of the output by name.
pub(super) const ENTRIES: &str = "entries";

/// The Swift files directly in `directory`, in order.
pub(super) fn swift_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let listing = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
    let mut files = Vec::new();
    for entry in listing {
        let path = entry
            .map_err(|error| format!("cannot list {}: {error}", directory.display()))?
            .path();
        if path
            .extension()
            .is_some_and(|extension| extension == EXTENSION)
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// The warnings generated code may draw. `unreachable_code` is Swift's report of a branch its
/// constant folding proves dead: a branch of the Rust program's own, which Rust accepts.
const ALLOWED: &[&str] = &["unreachable_code"];

/// What `line` of `swiftc`'s output fails the check with: an error, or a warning not allowed.
fn failure(line: &str) -> Option<(&str, &str, &str)> {
    for kind in ["error", "warning"] {
        if let Some((location, message)) = line.split_once(&format!(": {kind}: ")) {
            let allowed = kind == "warning"
                && ALLOWED
                    .iter()
                    .any(|name| message.contains(&format!("[{name}]")));
            return (!allowed).then_some((location, kind, message));
        }
    }
    None
}

/// Runs `command`; what it reported when it failed or warned of what is not allowed.
pub(super) fn compiled(mut command: Command) -> Result<Option<String>, String> {
    let output = command
        .output()
        .map_err(|error| format!("cannot run swiftc: {error}"))?;
    let reported = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if output.status.success() && reported.lines().all(|line| failure(line).is_none()) {
        return Ok(None);
    }
    Ok(Some(reported))
}

/// `name` as a Swift identifier, whatever word it is.
fn quoted(name: &str) -> String {
    format!("`{name}`")
}

/// What makes of what an entry gave what the host does: on a Mac `RydshiftApple`'s, which turns
/// the main run loop between polls of a future, and elsewhere the runtime's, which blocks.
const HOST_ENTRIES: &str = if cfg!(target_vendor = "apple") {
    "Entries"
} else {
    "BlockingEntries"
};

/// The source of the program that runs one of `cases` of the crate `krate` by name, against
/// `package`: the runtime written for a program that aborts on a panic throws none.
fn entries_source(krate: &str, cases: &[(String, String)], package: RuntimePackage) -> String {
    let run = match package {
        RuntimePackage::Unwinding => format!("() throws(Panic) in try {HOST_ENTRIES}.awaited(try"),
        RuntimePackage::Aborting => format!("() in {HOST_ENTRIES}.awaited("),
    };
    let imports: String = RUNTIME_PRODUCTS
        .iter()
        .map(|product| format!("import {product}\n"))
        .collect();
    let mut source = format!(
        "{imports}import {krate}\n\n@main\nenum ConformanceEntries {{\n    \
         static func main() {{\n        StdLocations.set({}.{}.{})\n        let arguments = CommandLine.arguments\n        \
         guard arguments.count == 4 else {{\n            \
         Io.writeStderr(Array(\"usage: entries <module> <entry> <panic file>\\n\".utf8))\n            \
         Io.exit(2)\n        }}\n        switch (arguments[1], arguments[2]) {{\n",
        quoted(krate),
        ROOT,
        STD_LOCATIONS,
    );
    for (module, entry) in cases {
        source.push_str(&format!(
            "        case ({module:?}, {entry:?}):\n            \
             Process.runEntry({{ {run} {}.{}.{}.{}()) }}, panicFile: arguments[3])\n",
            quoted(krate),
            ROOT,
            quoted(module),
            quoted(entry),
        ));
    }
    source.push_str(
        "        default:\n            \
         Io.writeStderr(Array(\"no entry \\(arguments[1])::\\(arguments[2])\\n\".utf8))\n            \
         Io.exit(2)\n        }\n    }\n}\n",
    );
    source
}

/// Where a diagnostic of `swiftc` at `path` belongs: a fixture module of the output, a binary,
/// or neither.
pub(super) enum Owner {
    Module(String),
    Binary(String),
    Global,
}

pub(super) fn owner(out: &Path, path: &Path) -> Owner {
    let Ok(relative) = path.strip_prefix(out) else {
        return Owner::Global;
    };
    let mut parts = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned());
    match (parts.next(), parts.next()) {
        (Some(directory), Some(file)) if directory == "bin" => {
            let name = file.trim_end_matches(&format!(".{EXTENSION}")).to_owned();
            Owner::Binary(name)
        }
        (Some(file), None) => {
            let stem = file.trim_end_matches(&format!(".{EXTENSION}"));
            let top = stem.split('.').next().unwrap_or(stem);
            // The island values every module may hand the program are the crate's, as its root is.
            if top == "lib" || top == rydshift_ir::island::shim::values::MODULE {
                return Owner::Global;
            }
            let reserved = description()
                .layout
                .reserved
                .iter()
                .any(|name| top.trim_end_matches('_') == name && top.ends_with('_'));
            let module = if reserved {
                top.strip_suffix('_').unwrap_or(top)
            } else {
                top
            };
            Owner::Module(module.to_owned())
        }
        _ => Owner::Global,
    }
}

/// Files each failure `swiftc` reported to where it belongs.
pub(super) fn attribute(out: &Path, shared: &[String], reported: &str, report: &mut CheckReport) {
    let mut found = false;
    for line in reported.lines() {
        let Some((location, kind, message)) = failure(line) else {
            continue;
        };
        found = true;
        let file = location.split(':').next().unwrap_or(location);
        let path = Path::new(file);
        let position = location.get(file.len()..).unwrap_or_default();
        let shown = path.strip_prefix(out).map_or_else(
            |_| line.to_owned(),
            |relative| format!("{}{position}: {kind}: {message}", relative.display()),
        );
        match owner(out, path) {
            // What the fixture modules share fails every one of them.
            Owner::Module(module) if shared.contains(&module) => report.global.push(shown),
            Owner::Module(module) => report.per_module.entry(module).or_default().push(shown),
            Owner::Binary(binary) => report.per_binary.entry(binary).or_default().push(shown),
            Owner::Global => report.global.push(shown),
        }
    }
    if !found {
        report.global.push(reported.to_owned());
    }
}

/// How compiling the library ended: with what compiles of it, or with an error of no module's.
#[derive(PartialEq, Eq)]
enum Left {
    Compiled,
    Unattributed,
}

/// Compiles `library` by `command` until what is left of it compiles, leaving out each module
/// whose Swift does not, with its errors in `report` as its own.
fn leave_failing_out(
    out: &Path,
    shared: &[String],
    library: &mut Vec<PathBuf>,
    report: &mut CheckReport,
    command: &dyn Fn(&[PathBuf]) -> Command,
) -> Result<Left, String> {
    while !library.is_empty() {
        let Some(reported) = compiled(command(library))? else {
            break;
        };
        let mut attempt = CheckReport::default();
        attribute(out, shared, &reported, &mut attempt);
        let failing: BTreeSet<String> = attempt.per_module.keys().cloned().collect();
        for (module, errors) in attempt.per_module {
            report.per_module.entry(module).or_default().extend(errors);
        }
        report.per_binary.extend(attempt.per_binary);
        if failing.is_empty() || !attempt.global.is_empty() {
            report.global.extend(attempt.global);
            return Ok(Left::Unattributed);
        }
        library.retain(
            |file| !matches!(owner(out, file), Owner::Module(module) if failing.contains(&module)),
        );
    }
    Ok(Left::Compiled)
}

pub(super) fn check(arguments: &Arguments) -> Result<CheckReport, String> {
    if let Some(platform) = Checked::of(&arguments.options)? {
        return super::platform::check(arguments, platform);
    }
    let root = arguments.root()?;
    let deployment = super::platform::deployment(&arguments.options, MACOS_BASELINE);
    let out = required(arguments.out.as_deref(), "--out")?;
    let runtime = runtime(root, RuntimePackage::of(out)?)?;
    let krate = required(arguments.krate.as_deref(), "--crate")?;
    let build = build_directory(out);
    if build.exists() {
        std::fs::remove_dir_all(&build)
            .map_err(|error| format!("cannot empty {}: {error}", build.display()))?;
    }
    let modules_directory = build.join("Modules");
    std::fs::create_dir_all(&modules_directory)
        .map_err(|error| format!("cannot make {}: {error}", modules_directory.display()))?;
    let mut report = CheckReport::default();
    let islands = Islands::of(out, &arguments.packages)?;
    // Each dependency is a module of its own, which the library imports and its programs link.
    let mut linked = Vec::new();
    for dependency in dependencies(out, &arguments.packages)? {
        let mut command = swiftc(&runtime, deployment, Compilation::Batched);
        islands.include(&mut command);
        command
            .args([
                "-parse-as-library",
                "-emit-library",
                "-static",
                "-emit-module",
            ])
            .args(["-module-name", &dependency.module])
            .arg("-emit-module-path")
            .arg(modules_directory.join(format!("{}.swiftmodule", dependency.module)))
            .arg("-I")
            .arg(&modules_directory)
            .arg("-o")
            .arg(build.join(format!("lib{}.a", dependency.module)))
            .args(&dependency.files);
        if let Some(reported) = compiled(command)? {
            attribute(out, &arguments.shared, &reported, &mut report);
            return Ok(report);
        }
        linked.push(format!("-l{}", dependency.module));
    }
    // The library is compiled of its root and the modules checked, so one that is not checked
    // cannot stop the build of one that is.
    let checked: BTreeSet<&str> = arguments.modules.iter().map(String::as_str).collect();
    let mut library: Vec<PathBuf> = swift_files(out)?
        .into_iter()
        .filter(|file| match owner(out, file) {
            Owner::Module(module) => {
                checked.contains(module.as_str()) || arguments.shared.contains(&module)
            }
            Owner::Binary(_) | Owner::Global => true,
        })
        .collect();
    // A module whose Swift does not compile is left out and the rest compiled again, so its
    // errors are its own and the others still run. Those that do not typecheck are left out
    // first, as a typecheck is quick beside the optimized build of the rest.
    let typechecked = |files: &[PathBuf]| {
        let mut command = swiftc(&runtime, deployment, Compilation::Batched);
        islands.include(&mut command);
        command
            .args(["-parse-as-library", "-typecheck"])
            .args(["-module-name", krate])
            .arg("-I")
            .arg(&modules_directory)
            .args(files);
        command
    };
    let built = |files: &[PathBuf]| {
        let mut command = swiftc(&runtime, deployment, Compilation::Batched);
        islands.include(&mut command);
        command
            .args([
                "-parse-as-library",
                "-emit-library",
                "-static",
                "-emit-module",
            ])
            .args(["-module-name", krate])
            .arg("-emit-module-path")
            .arg(modules_directory.join(format!("{krate}.swiftmodule")))
            .arg("-I")
            .arg(&modules_directory)
            .arg("-o")
            .arg(build.join(format!("lib{krate}.a")))
            .args(files);
        command
    };
    for command in [&typechecked as &dyn Fn(&[PathBuf]) -> Command, &built] {
        if leave_failing_out(out, &arguments.shared, &mut library, &mut report, command)?
            == Left::Unattributed
        {
            return Ok(report);
        }
    }
    let cases: Vec<(String, String)> = arguments
        .cases
        .iter()
        .filter(|(module, _)| {
            checked.contains(module.as_str())
                && library.iter().any(
                    |file| matches!(owner(out, file), Owner::Module(written) if written == *module),
                )
        })
        .cloned()
        .collect();
    if !library.is_empty() && !cases.is_empty() {
        let source = build.join(format!("{ENTRIES}.{EXTENSION}"));
        std::fs::write(
            &source,
            entries_source(krate, &cases, RuntimePackage::of(out)?),
        )
        .map_err(|error| format!("cannot write {}: {error}", source.display()))?;
        let mut command = swiftc(&runtime, deployment, Compilation::WholeModule);
        islands.include(&mut command);
        command
            .args(["-parse-as-library", "-module-name", "conformance_entries"])
            .arg("-I")
            .arg(&modules_directory)
            .arg("-L")
            .arg(&build)
            .args(
                RUNTIME_PRODUCTS
                    .iter()
                    .rev()
                    .map(|product| format!("-l{product}")),
            )
            .arg(format!("-l{krate}"))
            .args(&linked);
        // A linker that reads archives in order, as GNU's does, finds the island's functions
        // only after the libraries that call them.
        link(&mut command, None, &library_archive(out, krate));
        command.arg(&source).arg("-o").arg(build.join(ENTRIES));
        if let Some(reported) = compiled(command)? {
            attribute(out, &arguments.shared, &reported, &mut report);
        }
    }
    for binary in &arguments.binaries {
        let mut files = vec![out.join("bin").join(format!("{binary}.{EXTENSION}"))];
        files.extend(swift_files(&out.join("bin").join(binary))?);
        let program = build.join("bin").join(binary);
        if let Some(parent) = program.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
        }
        let mut command = swiftc(&runtime, deployment, Compilation::WholeModule);
        islands.include(&mut command);
        command
            .args(["-parse-as-library", "-module-name", binary])
            .arg("-I")
            .arg(&modules_directory)
            .arg("-L")
            .arg(&build)
            .args(
                RUNTIME_PRODUCTS
                    .iter()
                    .rev()
                    .map(|product| format!("-l{product}")),
            );
        if !library.is_empty() {
            command.arg(format!("-l{krate}"));
        }
        command.args(&linked);
        link(
            &mut command,
            Some(&binary_archive(out, binary)),
            &library_archive(out, krate),
        );
        command.args(&files).arg("-o").arg(&program);
        if let Some(reported) = compiled(command)? {
            let mut binary_report = CheckReport::default();
            attribute(out, &arguments.shared, &reported, &mut binary_report);
            let mut errors: Vec<String> =
                binary_report.per_binary.into_values().flatten().collect();
            errors.extend(binary_report.per_module.into_values().flatten());
            errors.extend(binary_report.global);
            report
                .per_binary
                .entry(binary.clone())
                .or_default()
                .extend(errors);
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::failure;

    #[test]
    fn an_error_fails_the_check() {
        let line = "out/a.swift:3:9: error: cannot find 'x' in scope [cannot_find_in_scope]";
        assert_eq!(
            failure(line),
            Some((
                "out/a.swift:3:9",
                "error",
                "cannot find 'x' in scope [cannot_find_in_scope]"
            ))
        );
    }

    #[test]
    fn a_warning_fails_the_check_unless_it_is_allowed() {
        let unused = "out/a.swift:4:13: warning: immutable value 'v' was never used [no_usage]";
        assert_eq!(failure(unused).map(|(_, kind, _)| kind), Some("warning"));
        let dead = "out/a.swift:5:9: warning: will never be executed [unreachable_code]";
        assert_eq!(failure(dead), None);
    }

    #[test]
    fn notes_and_source_excerpts_do_not_fail_it() {
        assert_eq!(
            failure("  |         `- warning: will never be executed [unreachable_code]"),
            None
        );
        assert_eq!(
            failure("out/a.swift:3:9: note: condition always evaluates to false"),
            None
        );
    }
}
