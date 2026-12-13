//! The cargo run that analyses a package: its crates' sessions, and those of its dependencies that
//! are not analysed or whose source changed since.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Stdio};

use serde::Deserialize;

use crate::driver::resume::PackageFiles;
use crate::driver::roles::{forget, is_recorded};

/// The parts the build reads of what cargo says of each unit, finished or kept from before.
#[derive(Deserialize)]
struct Message {
    reason: String,
    manifest_path: Option<PathBuf>,
    target: Option<Target>,
    #[serde(default)]
    filenames: Vec<PathBuf>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
}

impl Target {
    /// The name the package's files have for it: `lib-` or `bin-`, and the crate. A build script
    /// has none.
    fn kept_as(&self) -> Option<String> {
        let crate_name = self.name.replace('-', "_");
        let is = |wanted: &str| self.kind.iter().any(|kind| kind == wanted);
        if is("bin") {
            Some(format!("bin-{crate_name}"))
        } else if is("lib") || is("rlib") {
            Some(format!("lib-{crate_name}"))
        } else {
            None
        }
    }
}

/// A crate of the package, by the name its files are kept as, and where rustc writes its outputs.
type OwnUnit = (String, PathBuf);

/// The unit the line `line` of cargo's output says is done, where it is of the package at
/// `manifest_path`. A line that is no message of cargo's is some session's own.
fn own_unit(line: &str, manifest_path: &Path) -> Option<OwnUnit> {
    let Ok(message) = serde_json::from_str::<Message>(line) else {
        println!("{line}");
        return None;
    };
    if message.reason != "compiler-artifact"
        || message.manifest_path.as_deref() != Some(manifest_path)
    {
        return None;
    }
    let out_dir = message.filenames.first()?.parent()?.to_path_buf();
    Some((message.target?.kept_as()?, out_dir))
}

/// Runs `check` on the package at `manifest_path`, whose crates keep what they make in `files`:
/// whether it succeeded. A crate whose files another unit of it made since, one of other features
/// or dependencies, is analysed again, as cargo would keep the unit it has.
pub(super) fn analyse(
    check: &dyn Fn() -> Process,
    manifest_path: &Path,
    files: &PackageFiles,
) -> Result<bool, String> {
    let Some(units) = run(check(), manifest_path)? else {
        return Ok(false);
    };
    let mut replaced = false;
    for (name, out_dir) in &units {
        if !is_recorded(files.directory(), name, out_dir)? {
            forget(out_dir)?;
            replaced = true;
        }
    }
    Ok(!replaced || run(check(), manifest_path)?.is_some())
}

/// Runs `check`, and gives the units of the package at `manifest_path` it says are done, or
/// nothing where it failed, which was reported.
fn run(mut check: Process, manifest_path: &Path) -> Result<Option<Vec<OwnUnit>>, String> {
    let mut cargo = check
        .arg("--message-format=json-render-diagnostics")
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run cargo check: {error}"))?;
    let mut units = Vec::new();
    if let Some(output) = cargo.stdout.take() {
        for line in BufReader::new(output).lines() {
            let line =
                line.map_err(|error| format!("cannot read what cargo check says: {error}"))?;
            units.extend(own_unit(&line, manifest_path));
        }
    }
    let status = cargo
        .wait()
        .map_err(|error| format!("cannot run cargo check: {error}"))?;
    Ok(status.success().then_some(units))
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::own_unit;

    #[test]
    fn a_unit_is_the_package_s_by_its_manifest_and_its_target() {
        let artifact = |manifest: &str, kind: &str, name: &str| {
            format!(
                "{{\"reason\":\"compiler-artifact\",\"manifest_path\":\"{manifest}\",\"target\":{{\"kind\":[\"{kind}\"],\"name\":\"{name}\"}},\"filenames\":[\"/t/build/app/a/out/libapp.rmeta\"]}}"
            )
        };
        let own = Path::new("/app/Cargo.toml");
        let found = |kind, name| own_unit(&artifact("/app/Cargo.toml", kind, name), own);
        let out = PathBuf::from("/t/build/app/a/out");
        assert_eq!(
            found("lib", "app"),
            Some(("lib-app".to_owned(), out.clone()))
        );
        assert_eq!(
            found("bin", "my-tool"),
            Some(("bin-my_tool".to_owned(), out))
        );
        assert_eq!(found("custom-build", "build-script-build"), None);
        assert_eq!(
            own_unit(&artifact("/base/Cargo.toml", "lib", "base"), own),
            None
        );
        assert_eq!(
            own_unit("{\"reason\":\"build-finished\",\"success\":true}", own),
            None
        );
    }
}
