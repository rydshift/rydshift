//! A build that stopped, run again: what it finished is kept, and only the rest is done.

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use support::{driver, scratch, text, write};

/// A package with a library, a binary and a dependency, and where its builds go.
struct Project {
    directory: PathBuf,
    plugin: PathBuf,
}

/// The sessions a build ran: what each analysed, or compiled into an island, by crate.
#[derive(Debug, Default, PartialEq, Eq)]
struct Sessions {
    analysed: BTreeSet<String>,
    islands: BTreeSet<String>,
}

const BROKEN: &str =
    "fn main() {\n    let count: u32 = \"three\";\n    println!(\"{count}\");\n}\n";
const MENDED: &str = "fn main() {\n    println!(\"{}\", app::doubled(3));\n}\n";

impl Project {
    fn new() -> Result<Project, String> {
        let directory = scratch("resume")?;
        for made in ["base/src", "app/src/bin"] {
            std::fs::create_dir_all(directory.join(made)).map_err(|error| error.to_string())?;
        }
        write(
            &directory.join("base/Cargo.toml"),
            "[package]\nname = \"base\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )?;
        write(
            &directory.join("base/src/lib.rs"),
            "pub fn twice(value: u32) -> u32 {\n    value * 2\n}\n",
        )?;
        write(
            &directory.join("app/Cargo.toml"),
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nbase = { path = \"../base\" }\n\n[workspace]\n",
        )?;
        write(
            &directory.join("app/src/lib.rs"),
            "pub fn doubled(value: u32) -> u32 {\n    let pointer = &value as *const u32;\n    base::twice(unsafe { pointer.read() })\n}\n",
        )?;
        write(&directory.join("app/src/bin/tool.rs"), BROKEN)?;
        // A copy of the plugin, which the test rebuilds without rebuilding it.
        let plugin = directory.join("plugin");
        std::fs::copy(support::plugin(), &plugin).map_err(|error| error.to_string())?;
        Ok(Project { directory, plugin })
    }

    /// Builds the package into `out`: whether it succeeded, and the sessions it ran.
    fn build(&self, out: &Path) -> Result<(bool, Sessions), String> {
        let runs = self.directory.join("runs");
        match std::fs::remove_dir_all(&runs) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
        let built = driver()
            .args(["build", "--backend", "typescript", "--islands"])
            .arg("--manifest-path")
            .arg(self.directory.join("app/Cargo.toml"))
            .arg("--target-dir")
            .arg(self.directory.join("target"))
            .arg("--out")
            .arg(out)
            .env("RYDSHIFT_PLUGIN", &self.plugin)
            .env("RYDSHIFT_KEEP_RUNS", &runs)
            .output()
            .map_err(|error| format!("cannot run rydshift: {error}"))?;
        println!("{}", text(&built.stderr));
        let mut sessions = Sessions::default();
        let entries = match std::fs::read_dir(&runs) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok((built.status.success(), sessions));
            }
            Err(error) => return Err(error.to_string()),
        };
        for entry in entries {
            let path = entry.map_err(|error| error.to_string())?.path();
            let run = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
            let name = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .and_then(|stem| stem.rsplit_once('-'))
                .map(|(name, _)| name.to_owned())
                .ok_or("a kept run has no crate")?;
            // Cargo asks what rustc knows of a target with a crate of no source.
            if !["base", "app", "tool"].contains(&name.as_str()) {
                continue;
            }
            if run.contains("\"RYDSHIFT_ISLAND\"") {
                sessions.islands.insert(name);
            } else {
                sessions.analysed.insert(name);
            }
        }
        Ok((built.status.success(), sessions))
    }
}

fn crates(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn a_build_goes_on_from_where_the_last_one_stopped() -> Result<(), String> {
    let project = Project::new()?;
    let out = project.directory.join("out");
    let (built, sessions) = project.build(&out)?;
    assert!(!built);
    assert_eq!(sessions.analysed, crates(&["app", "base", "tool"]));

    // The library and the dependency are done, and the binary is not.
    write(&project.directory.join("app/src/bin/tool.rs"), MENDED)?;
    let (built, sessions) = project.build(&out)?;
    assert!(built);
    assert_eq!(sessions.analysed, crates(&["tool"]));
    let written = ["index.ts", "app.wasm", "bin/tool.ts"];
    for file in written {
        assert!(out.join(file).is_file(), "no {file} was written");
    }

    // With nothing changed nothing is done again, wherever it is written.
    let elsewhere = project.directory.join("elsewhere");
    let (built, sessions) = project.build(&elsewhere)?;
    assert!(built);
    assert_eq!(sessions, Sessions::default());
    for file in written {
        let read = |out: &Path| std::fs::read(out.join(file)).map_err(|error| error.to_string());
        assert_eq!(read(&elsewhere)?, read(&out)?, "{file} differs");
    }

    // An island that is not there is built again, from the analysis that is.
    let island = project.directory.join("target/rydshift/cache");
    remove_islands(&island)?;
    let (built, sessions) = project.build(&out)?;
    assert!(built);
    assert!(sessions.analysed.is_empty() && sessions.islands.contains("app"));

    // Another build of the back end generates the package again and no dependency.
    std::fs::File::options()
        .append(true)
        .open(&project.plugin)
        .and_then(|plugin| plugin.set_modified(std::time::SystemTime::now()))
        .map_err(|error| error.to_string())?;
    let (built, sessions) = project.build(&out)?;
    assert!(built);
    assert_eq!(sessions.analysed, crates(&["app", "tool"]));

    // A dependency whose source changed is analysed again, with what depends on it.
    write(
        &project.directory.join("base/src/lib.rs"),
        "pub fn twice(value: u32) -> u32 {\n    value + value\n}\n",
    )?;
    let (built, sessions) = project.build(&out)?;
    assert!(built);
    assert_eq!(sessions.analysed, crates(&["app", "base", "tool"]));
    Ok(())
}

/// Removes every built island under `directory`.
fn remove_islands(directory: &Path) -> Result<(), String> {
    for entry in std::fs::read_dir(directory).map_err(|error| error.to_string())? {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_dir() {
            remove_islands(&path)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "wasm")
        {
            std::fs::remove_file(&path).map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}
