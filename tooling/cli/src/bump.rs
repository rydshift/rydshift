//! `bump <root> <version>`: writes the one version of everything published, which `pixi run bump`
//! runs, and the lock file of the crates it changed.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, ExitCode};

#[path = "versions.rs"]
mod versions;

use versions::{PLACES, Version, read};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [root, version] = arguments.as_slice() else {
        eprintln!("usage: pixi run bump <major.minor.patch>");
        return ExitCode::FAILURE;
    };
    match bump(Path::new(root), version) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("bump: {error}");
            ExitCode::FAILURE
        }
    }
}

fn bump(root: &Path, version: &str) -> Result<(), String> {
    let version: Version = version.parse()?;
    for (file, current) in versions::written(root)? {
        if current > version {
            return Err(format!("{file} is already at {current}"));
        }
    }
    write(root, version)?;
    let status = Command::new("cargo")
        .args(["update", "--workspace", "--offline"])
        .current_dir(root)
        .status()
        .map_err(|error| format!("cannot run cargo: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("the lock file was not updated: {status}"))
    }
}

/// Writes `version` in every place, once each has been read and changed.
fn write(root: &Path, version: Version) -> Result<(), String> {
    let mut files: BTreeMap<&str, String> = BTreeMap::new();
    for place in &PLACES {
        let text = match files.remove(place.file) {
            Some(text) => text,
            None => read(root, place.file)?,
        };
        let (before, _, after) = place.parts(&text)?;
        files.insert(place.file, format!("{before}{version}{after}"));
    }
    for (file, text) in files {
        std::fs::write(root.join(file), text)
            .map_err(|error| format!("cannot write {file}: {error}"))?;
    }
    Ok(())
}
