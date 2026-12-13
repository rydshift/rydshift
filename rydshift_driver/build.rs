//! Hashes the sources an analysis depends on into `RYDSHIFT_ANALYSIS_SOURCES`, which the stamp of
//! a target directory's analysis holds: a driver rebuilt for a change to what runs around the
//! analysis alone keeps what it analysed. `RYDSHIFT_DRIVER_SOURCES` is the hash of all of them.

#[path = "build/sources.rs"]
mod sources;

use std::hash::{DefaultHasher, Hasher};
use std::path::Path;

fn main() -> Result<(), String> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|error| format!("cannot read CARGO_MANIFEST_DIR: {error}"))?;
    let driver = Path::new(&manifest);
    let workspace = driver
        .parent()
        .ok_or_else(|| format!("{} has no parent directory", driver.display()))?;
    let mut hasher = DefaultHasher::new();
    let mut around = DefaultHasher::new();
    let source = driver.join("src");
    for (name, path) in sources::files(&source)? {
        if sources::analysed(&name) {
            sources::hash_file(&format!("src/{name}"), &path, &mut hasher)?;
        } else {
            sources::hash_file(&format!("src/{name}"), &path, &mut around)?;
        }
    }
    let ir = workspace.join("rydshift_ir").join("src");
    for (name, path) in sources::files(&ir)? {
        sources::hash_file(&format!("rydshift_ir/{name}"), &path, &mut hasher)?;
    }
    for name in [
        "Cargo.lock",
        "rust-toolchain.toml",
        "rydshift_driver/Cargo.toml",
        "rydshift_ir/Cargo.toml",
    ] {
        sources::hash_file(name, &workspace.join(name), &mut hasher)?;
    }
    for watched in [
        source,
        ir,
        workspace.join("Cargo.lock"),
        workspace.join("rust-toolchain.toml"),
        workspace.join("rydshift_ir").join("Cargo.toml"),
        driver.join("build"),
    ] {
        println!("cargo::rerun-if-changed={}", watched.display());
    }
    println!(
        "cargo::rustc-env=RYDSHIFT_ANALYSIS_SOURCES={:016x}",
        hasher.finish()
    );
    println!(
        "cargo::rustc-env=RYDSHIFT_DRIVER_SOURCES={:016x}{:016x}",
        hasher.finish(),
        around.finish()
    );
    Ok(())
}
