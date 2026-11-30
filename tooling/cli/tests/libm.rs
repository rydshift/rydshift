//! `tooling/oracles/libm` is the pinned toolchain's own libm as it is: what the runtimes port and
//! the native reference of parity computes with. A toolchain bump copies it again with `pixi run
//! generate:libm`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// What builds the crate, as `tooling/generate-libm.ts` copies it.
const COPIED: [&str; 5] = [
    "Cargo.toml",
    "build.rs",
    "configure.rs",
    "LICENSE.txt",
    "src",
];

/// Each file under `root` of the entries `COPIED` names, by its path from `root`.
fn files_of(root: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let mut files = BTreeMap::new();
    let mut pending: Vec<PathBuf> = COPIED.iter().map(|name| root.join(name)).collect();
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            let entries = std::fs::read_dir(&path)
                .map_err(|error| format!("cannot list {}: {error}", path.display()))?;
            for entry in entries {
                let entry =
                    entry.map_err(|error| format!("cannot list {}: {error}", path.display()))?;
                pending.push(entry.path());
            }
        } else {
            let relative = path.strip_prefix(root).map_err(|error| {
                format!("{} is outside {}: {error}", path.display(), root.display())
            })?;
            let bytes = std::fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            files.insert(relative.to_path_buf(), bytes);
        }
    }
    Ok(files)
}

#[test]
fn the_vendored_libm_is_the_toolchains() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let printed = Command::new("rustc")
        .args(["--print", "sysroot"])
        .current_dir(&root)
        .output()
        .map_err(|error| format!("cannot run rustc for its sysroot: {error}"))?;
    assert!(printed.status.success(), "rustc --print sysroot failed");
    let sysroot = PathBuf::from(String::from_utf8_lossy(&printed.stdout).trim());
    let toolchains =
        files_of(&sysroot.join("lib/rustlib/src/rust/library/compiler-builtins/libm"))?;
    assert!(
        !toolchains.is_empty(),
        "the toolchain has no libm source: install `rust-src`"
    );
    let vendored = files_of(&root.join("tooling/oracles/libm"))?;
    let differing: BTreeSet<String> = toolchains
        .keys()
        .chain(vendored.keys())
        .filter(|path| toolchains.get(*path) != vendored.get(*path))
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        differing.is_empty(),
        "tooling/oracles/libm is not the toolchain's libm, run `pixi run generate:libm`: {}",
        differing.into_iter().collect::<Vec<_>>().join(", ")
    );
    Ok(())
}
