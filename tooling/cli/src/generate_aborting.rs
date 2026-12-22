//! `generate-aborting <root> [options]`: writes each part of the aborting runtime that is stale
//! with the rewriter in `tooling/aborting`, and records the hash the gate checks. What it writes
//! may repeat a Swift lint violation the source already has; a part that adds one is not recorded.
//!
//! By default, tracks per-file normalized Swift hashes in `target/swift/aborting-state/` so single
//! file edits only re-run `EffectRemover` on changed files and seed unchanged files from existing
//! outputs in `mirror/swift-aborting` while still type-checking the full module. Explicit scoping
//! is also supported via `--only <path>`, `--changed` (git-modified files), `--module <name>`,
//! `--part runtime|tests`, and `--full`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[path = "aborting_lint.rs"]
mod aborting_lint;
#[path = "swift_source.rs"]
mod swift_source;

use swift_source::Part;

struct Options {
    root: PathBuf,
    full: bool,
    changed: bool,
    parts: Vec<Part>,
    modules: Vec<String>,
    only: Vec<String>,
}

fn usage() -> &'static str {
    "usage: generate-aborting <repository root> [--full] [--changed] [--part runtime|tests] [--module <name>]... [--only <path>]..."
}

fn parse_options() -> Result<Options, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(root_arg) = args.first() else {
        return Err(usage().to_owned());
    };
    let mut full = false;
    let mut changed = false;
    let mut parts = Vec::new();
    let mut modules = Vec::new();
    let mut only = Vec::new();
    let mut index = 1_usize;
    while let Some(arg) = args.get(index) {
        match arg.as_str() {
            "--full" => {
                full = true;
                index = index.saturating_add(1);
            }
            "--changed" => {
                changed = true;
                index = index.saturating_add(1);
            }
            "--part" => {
                let value = args
                    .get(index.saturating_add(1))
                    .ok_or_else(|| "--part requires runtime or tests".to_owned())?;
                match value.as_str() {
                    "runtime" => parts.push(Part::Runtime),
                    "tests" => parts.push(Part::Tests),
                    other => return Err(format!("unknown --part `{other}`")),
                }
                index = index.saturating_add(2);
            }
            "--module" => {
                let value = args
                    .get(index.saturating_add(1))
                    .ok_or_else(|| "--module requires a module name".to_owned())?;
                modules.push(value.clone());
                index = index.saturating_add(2);
            }
            "--only" => {
                let value = args
                    .get(index.saturating_add(1))
                    .ok_or_else(|| "--only requires a path".to_owned())?;
                only.push(value.clone());
                index = index.saturating_add(2);
            }
            other if !other.starts_with('-') => {
                only.push(other.to_owned());
                index = index.saturating_add(1);
            }
            other => return Err(format!("unknown option `{other}`\n{}", usage())),
        }
    }
    if parts.is_empty() {
        parts.extend(Part::ALL);
    }
    Ok(Options {
        root: PathBuf::from(root_arg),
        full,
        changed,
        parts,
        modules,
        only,
    })
}

fn main() -> ExitCode {
    let options = match parse_options() {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    let mut scoped_inputs = options.only.clone();
    if options.changed {
        match git_changed_swift(&options.root) {
            Ok(paths) => scoped_inputs.extend(paths),
            Err(error) => {
                eprintln!("generate-aborting: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    for part in &options.parts {
        if let Err(error) = generate(*part, &options, &scoped_inputs) {
            eprintln!("generate-aborting: {}: {error}", part.name());
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

#[derive(Default)]
struct PartState {
    rewriter: String,
    files: BTreeMap<String, (String, String)>,
}

fn state_path(root: &Path, part: Part) -> PathBuf {
    root.join(format!("target/swift/aborting-state/{}.txt", part.name()))
}

fn read_state(root: &Path, part: Part) -> Option<PartState> {
    let text = std::fs::read_to_string(state_path(root, part)).ok()?;
    let mut state = PartState::default();
    for line in text.lines() {
        if let Some(hash) = line.strip_prefix("rewriter ") {
            state.rewriter = hash.to_owned();
        } else if let Some(rest) = line.strip_prefix("file ") {
            let mut fields = rest.split('\t');
            if let (Some(path), Some(src), Some(out)) =
                (fields.next(), fields.next(), fields.next())
            {
                state
                    .files
                    .insert(path.to_owned(), (src.to_owned(), out.to_owned()));
            }
        }
    }
    (!state.rewriter.is_empty()).then_some(state)
}

fn write_state(root: &Path, part: Part) -> Result<(), String> {
    let rewriter = Part::rewriter_hash(root)?;
    let inputs = part.input_file_hashes(root)?;
    let outputs = part.output_file_hashes(root)?;
    let mut text = format!("rewriter {rewriter}\n");
    for (path, src_hash) in inputs {
        let out_hash = outputs.get(&path).map(String::as_str).unwrap_or_default();
        text.push_str(&format!("file {path}\t{src_hash}\t{out_hash}\n"));
    }
    let path = state_path(root, part);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    std::fs::write(&path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Lists modified or untracked `.swift` files under `mirror/swift/` from `git status --porcelain`.
fn git_changed_swift(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(["status", "--porcelain", "--", "mirror/swift"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run git status: {error}"))?;
    if !output.status.success() {
        return Err(format!("git status failed: {}", output.status));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut found = Vec::new();
    for line in stdout.lines() {
        let Some(rest) = line.get(3..) else {
            continue;
        };
        let path = rest.rsplit(" -> ").next().unwrap_or(rest).trim();
        let path = path.trim_matches('"');
        if path.ends_with(".swift") {
            found.push(path.to_owned());
        }
    }
    Ok(found)
}

/// Resolves user-supplied scope specs (`--only` / `--changed`) against `available` file keys.
fn match_scope(specs: &[String], available: &BTreeMap<String, String>, part: Part) -> Vec<String> {
    let mut matched = BTreeSet::new();
    let prefixes: &[&str] = match part {
        Part::Runtime => &[
            "mirror/swift/Sources/",
            "mirror/swift-aborting/Sources/",
            "Sources/",
        ],
        Part::Tests => &[
            "mirror/swift/Tests/RydshiftMirrorTests/",
            "mirror/swift-aborting/Tests/RydshiftMirrorTests/",
            "Tests/RydshiftMirrorTests/",
            "RydshiftMirrorTests/",
        ],
    };
    for raw in specs {
        let normalized = raw.trim_start_matches("./").replace('\\', "/");
        let mut stripped = normalized.as_str();
        for prefix in prefixes {
            if let Some(rest) = stripped.strip_prefix(prefix) {
                stripped = rest;
                break;
            }
        }
        let stripped = stripped.trim_end_matches('/');
        for key in available.keys() {
            let matches_exact = key == stripped
                || key
                    .strip_prefix("RydshiftMirror/")
                    .is_some_and(|rel| rel == stripped)
                || key
                    .strip_prefix("RydshiftApple/")
                    .is_some_and(|rel| rel == stripped);
            let matches_dir = key.starts_with(&format!("{stripped}/"))
                || key
                    .strip_prefix("RydshiftMirror/")
                    .is_some_and(|rel| rel.starts_with(&format!("{stripped}/")))
                || key
                    .strip_prefix("RydshiftApple/")
                    .is_some_and(|rel| rel.starts_with(&format!("{stripped}/")));
            let matches_basename = !stripped.contains('/')
                && key.rsplit('/').next().is_some_and(|base| base == stripped);
            if matches_exact || matches_dir || matches_basename {
                matched.insert(key.clone());
            }
        }
    }
    matched.into_iter().collect()
}

/// Computes which files to scope fresh rewriting to: `None` means full regeneration, `Some(files)`
/// means seed all other files from `mirror/swift-aborting` and settle `files` + any ripples.
fn compute_scope(
    part: Part,
    options: &Options,
    scoped_inputs: &[String],
) -> Result<Option<Vec<String>>, String> {
    if options.full {
        return Ok(None);
    }
    let root = &options.root;
    let inputs = part.input_file_hashes(root)?;
    if !scoped_inputs.is_empty() || options.changed {
        return Ok(Some(match_scope(scoped_inputs, &inputs, part)));
    }
    let Some(state) = read_state(root, part) else {
        return Ok(None);
    };
    let current_rewriter = Part::rewriter_hash(root)?;
    if state.rewriter != current_rewriter {
        return Ok(None);
    }
    let outputs = part.output_file_hashes(root)?;
    let mut dirty = Vec::new();
    for (path, src_hash) in &inputs {
        let current_out = outputs.get(path);
        let unchanged = state.files.get(path).is_some_and(|(prev_src, prev_out)| {
            prev_src == src_hash && current_out.is_some_and(|out| out == prev_out)
        });
        if !unchanged {
            dirty.push(path.clone());
        }
    }
    Ok(Some(dirty))
}

/// The rewriter's executable, built. `swift run` resets every signal before it runs the
/// product, and prints a warning for each that glibc reserves.
fn rewriter(root: &Path) -> Result<PathBuf, String> {
    let swift = || {
        let mut command = Command::new("swift");
        command
            .args(["build", "--package-path", "tooling/aborting"])
            .args(["--scratch-path", "target/swift/aborting"])
            .args(["-c", "release", "--product", "Aborting"])
            .current_dir(root);
        command
    };
    let built = swift()
        .status()
        .map_err(|error| format!("cannot run swift: {error}"))?;
    if !built.success() {
        return Err(format!("the rewriter did not build: {built}"));
    }
    let shown = swift()
        .arg("--show-bin-path")
        .output()
        .map_err(|error| format!("cannot run swift: {error}"))?;
    if !shown.status.success() {
        return Err(format!(
            "swift names no bin path: {}: {}",
            shown.status,
            String::from_utf8_lossy(&shown.stderr)
        ));
    }
    let directory = String::from_utf8(shown.stdout)
        .map_err(|error| format!("swift's bin path is not UTF-8: {error}"))?;
    Ok(root.join(directory.trim()).join("Aborting"))
}

/// Writes `part`, where it is stale (or forced via `--full` / explicit scope), and records its
/// hash and incremental per-file state.
fn generate(part: Part, options: &Options, scoped_inputs: &[String]) -> Result<(), String> {
    let root = &options.root;
    let forced = options.full || !scoped_inputs.is_empty() || !options.modules.is_empty();
    if !forced && part.is_current(root)? {
        println!("aborting: {} current", part.name());
        write_state(root, part)?;
        return Ok(());
    }
    let sources = part.sources_hash(root)?;
    let scope = compute_scope(part, options, scoped_inputs)?;
    let mut command = Command::new(rewriter(root)?);
    command.arg(root).arg(part.name());
    if let Some(files) = &scope {
        command.arg("--scoped");
        for file in files {
            command.args(["--file", file]);
        }
    }
    if part == Part::Runtime {
        for module in &options.modules {
            command.args(["--module", module]);
        }
    }
    let status = command
        .current_dir(root)
        .status()
        .map_err(|error| format!("cannot run swift: {error}"))?;
    if !status.success() {
        return Err(format!("the rewriter failed: {status}"));
    }
    aborting_lint::lint_paths(root, &part.input_paths(root)?, &part.output_paths(root)?)?;
    // Only record the whole-part hash when no `--module` filter skipped another module of `part`.
    let partial_modules = part == Part::Runtime && !options.modules.is_empty();
    if !partial_modules {
        let record = part.record(root);
        std::fs::write(&record, part.written_hash(root, sources)?)
            .map_err(|error| format!("cannot write {}: {error}", record.display()))?;
        write_state(root, part)?;
    }
    Ok(())
}
