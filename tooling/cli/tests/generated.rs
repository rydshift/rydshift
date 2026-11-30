//! The generated code of each fixture module whose translated run last matched the native one,
//! held as an insta snapshot: a change to it that parity cannot see (an extra witness, an
//! allocation, a copy) shows as a diff to review (`cargo insta review`). The runner keeps the code
//! of each module that passed (`target/test-runner/<back end>.generated/<package>/`); one that
//! failed parity has none kept, and no snapshot taken. The standard library's sources are written
//! as `[rust-src]`, wherever this machine keeps them, and what the build's target is hashed into,
//! a crate's key and a type's identity, as `[crate]` and `[identity]`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

/// The back ends whose output is held, each by the name the runner keeps its code under.
const BACK_ENDS: [&str; 2] = ["swift", "typescript"];

/// Where the runner keeps `back_end`'s code, as it writes it.
fn kept(root: &Path, back_end: &str) -> PathBuf {
    std::env::var_os("RYDSHIFT_TEST_RECORD")
        .map_or_else(|| root.join("target/test-runner"), PathBuf::from)
        .join(format!("{back_end}.generated"))
}

/// Where the standard library's sources are on this machine, which rustc names the standard
/// library's call sites by, written in place of each: a snapshot holds no path of one machine's.
const RUST_SOURCE: &str = "[rust-src]";

/// The standard library's sources of the pinned toolchain, as rustc names them.
fn rust_source() -> Result<String, String> {
    let printed = std::process::Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()
        .map_err(|error| format!("cannot run rustc for its sysroot: {error}"))?;
    if !printed.status.success() {
        return Err(format!("rustc --print sysroot failed: {}", printed.status));
    }
    let sysroot = String::from_utf8(printed.stdout)
        .map_err(|error| format!("rustc printed a sysroot that is not UTF-8: {error}"))?;
    Ok(format!("{}/lib/rustlib/src/rust", sysroot.trim_end()))
}

/// Every file under `directory`, by its path from `directory`, sorted: none where no run kept
/// any.
fn files(directory: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut found = Vec::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(next) = pending.pop() {
        let listing = match std::fs::read_dir(&next) {
            Ok(listing) => listing,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("cannot list {}: {error}", next.display())),
        };
        for entry in listing {
            let path = entry
                .map_err(|error| format!("cannot list {}: {error}", next.display()))?
                .path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let relative = path
                .strip_prefix(directory)
                .map_err(|error| format!("{} is outside its store: {error}", path.display()))?
                .components()
                .map(|component| {
                    component
                        .as_os_str()
                        .to_str()
                        .map(str::to_owned)
                        .ok_or_else(|| format!("{} has a name that is not UTF-8", path.display()))
                })
                .collect::<Result<Vec<String>, String>>()?
                .join("__");
            found.push((relative, path));
        }
    }
    found.sort();
    Ok(found)
}

#[test]
fn generated_code_matches_its_snapshots() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("the cli package is not two directories below the workspace root")?;
    let sources = rust_source()?;
    let mut changed = Vec::new();
    for back_end in BACK_ENDS {
        let mut settings = insta::Settings::clone_current();
        settings.set_snapshot_path(root.join("tooling/cli/tests/snapshots").join(back_end));
        settings.set_prepend_module_to_snapshot(false);
        settings.set_omit_expression(true);
        // rustc's key of a crate and a type's identity hash the build's target among the rest, so
        // each machine gives the same crate and type another: a snapshot holds neither.
        settings.add_filter(r"\b\d{15,20}([:_])", "[crate]$1");
        settings.add_filter(
            r"(deps/[A-Za-z0-9_]+-\d+\.\d+\.\d+)-[0-9a-f]{16}\b",
            "${1}-[crate]",
        );
        settings.add_filter(r"\b([a-z0-9_]+_\d+_\d+_\d+)_[0-9a-f]{16}\b", "${1}_[crate]");
        // The platforms crate's version is the release's, and no change of the code is a bump's.
        settings.add_filter(r"\brydshift_\d+_\d+_\d+_", "rydshift_[version]_");
        settings.add_filter(
            r"\bdeps/rydshift-\d+\.\d+\.\d+-",
            "deps/rydshift-[version]-",
        );
        settings.add_filter(r#""[0-9a-f]{32}""#, r#""[identity]""#);
        for (name, file) in files(&kept(root, back_end))? {
            let code = std::fs::read_to_string(&file)
                .map_err(|error| format!("cannot read {}: {error}", file.display()))?
                .replace(&sources, RUST_SOURCE);
            let held = catch_unwind(AssertUnwindSafe(|| {
                settings.bind(|| insta::assert_snapshot!(name.clone(), code));
            }));
            if held.is_err() {
                changed.push(format!("{back_end}/{name}"));
            }
        }
    }
    assert!(
        changed.is_empty(),
        "generated code changed from its snapshot (review with `cargo insta review`):\n{}",
        changed.join("\n")
    );
    Ok(())
}
