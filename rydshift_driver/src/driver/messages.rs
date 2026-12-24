//! What cargo says of the crates of a run, compiled in it or kept from before.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Stdio};

use rydshift_ir::island::manifest::{Unit, unit_name};
use serde::Deserialize;

/// A library or a binary cargo has compiled, whose outputs a directory of its own has.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Artifact {
    /// The name rydshift's files have for the crate (`unit_name`).
    pub name: String,
    pub manifest_path: PathBuf,
    /// The source file of its root module, resolved.
    pub root: PathBuf,
    pub features: BTreeSet<String>,
    /// Where rustc writes its outputs, which no other unit of cargo's does.
    pub out_dir: PathBuf,
    /// Whether cargo kept it from an earlier run.
    pub fresh: bool,
}

/// A cargo run, and every library and binary it says is done.
pub(super) struct Ran {
    pub succeeded: bool,
    pub artifacts: Vec<Artifact>,
}

/// The parts the build reads of what cargo says of each unit.
#[derive(Deserialize)]
struct Message {
    reason: String,
    manifest_path: Option<PathBuf>,
    target: Option<Target>,
    #[serde(default)]
    features: BTreeSet<String>,
    #[serde(default)]
    filenames: Vec<PathBuf>,
    #[serde(default)]
    fresh: bool,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
    src_path: PathBuf,
}

impl Target {
    /// What rydshift's files name it, where it is a library or a binary. A build script or a
    /// procedural macro has no such name.
    fn unit_name(&self) -> Option<String> {
        let crate_name = self.name.replace('-', "_");
        let is = |wanted: &str| self.kind.iter().any(|kind| kind == wanted);
        if is("bin") {
            Some(unit_name(Unit::Binary, &crate_name))
        } else if is("lib") || is("rlib") {
            Some(unit_name(Unit::Library, &crate_name))
        } else {
            None
        }
    }
}

/// The crate the line `line` of cargo's output says is done. A line that is no message of cargo's
/// is some session's own, and is passed on.
fn artifact(line: &str) -> Result<Option<Artifact>, String> {
    let Ok(message) = serde_json::from_str::<Message>(line) else {
        println!("{line}");
        return Ok(None);
    };
    // What cargo puts where a build's results go is a copy, beside no unit.
    let out_dir = message
        .filenames
        .iter()
        .filter_map(|file| file.parent())
        .find(|directory| directory.ends_with("out"));
    let (true, Some(manifest_path), Some(target), Some(out_dir)) = (
        message.reason == "compiler-artifact",
        message.manifest_path,
        message.target,
        out_dir,
    ) else {
        return Ok(None);
    };
    let Some(name) = target.unit_name() else {
        return Ok(None);
    };
    Ok(Some(Artifact {
        name,
        manifest_path,
        root: resolved(&target.src_path)?,
        features: message.features,
        out_dir: out_dir.to_path_buf(),
        fresh: message.fresh,
    }))
}

/// `path` as the sessions know a source file: without a symbolic link.
pub(super) fn resolved(path: &Path) -> Result<PathBuf, String> {
    std::fs::canonicalize(path).map_err(|error| format!("cannot find {}: {error}", path.display()))
}

/// The argument that has cargo say what `run` reads.
pub(super) const FORMAT: &str = "--message-format=json-render-diagnostics";

/// Runs `cargo`, told `FORMAT`, whose errors and warnings go where its own would.
pub(super) fn run(mut cargo: Process) -> Result<Ran, String> {
    let mut running = cargo
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run cargo: {error}"))?;
    let mut artifacts = Vec::new();
    if let Some(output) = running.stdout.take() {
        for line in BufReader::new(output).lines() {
            let line = line.map_err(|error| format!("cannot read what cargo says: {error}"))?;
            artifacts.extend(artifact(&line)?);
        }
    }
    let status = running
        .wait()
        .map_err(|error| format!("cannot run cargo: {error}"))?;
    Ok(Ran {
        succeeded: status.success(),
        artifacts,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::artifact;

    #[test]
    fn a_crate_is_known_by_its_target_and_where_its_outputs_are() {
        let root = std::env::current_exe().expect("the test's own path");
        let root = std::fs::canonicalize(root).expect("a path that exists");
        let said = |kind: &str, name: &str, files: &str| {
            artifact(&format!(
                "{{\"reason\":\"compiler-artifact\",\"manifest_path\":\"/app/Cargo.toml\",\"target\":{{\"kind\":[\"{kind}\"],\"name\":\"{name}\",\"src_path\":\"{}\"}},\"features\":[\"doubled\"],\"fresh\":true,\"filenames\":[{files}]}}",
                root.display()
            ))
            .expect("the source is there")
        };
        let within = "\"/t/debug/my-tool\",\"/t/build/app/a/out/my_tool\"";
        let found = said("bin", "my-tool", within).expect("a binary");
        assert_eq!(found.name, "bin-my_tool");
        assert_eq!(found.root, root);
        assert_eq!(found.out_dir, PathBuf::from("/t/build/app/a/out"));
        assert!(found.features.contains("doubled") && found.fresh);
        assert_eq!(
            said("lib", "app", within).map(|found| found.name),
            Some("lib-app".to_owned())
        );
        assert_eq!(said("custom-build", "build-script-build", within), None);
        assert_eq!(said("bin", "my-tool", "\"/t/debug/my-tool\""), None);
        assert_eq!(
            artifact("{\"reason\":\"build-finished\",\"success\":true}"),
            Ok(None)
        );
    }
}
