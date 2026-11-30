//! Everything published is of one version, which `pixi run bump` writes.

use std::path::Path;

#[path = "../src/versions.rs"]
mod versions;

use versions::Version;

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn every_place_has_the_crates_version() -> Result<(), String> {
    let crates: Version = env!("CARGO_PKG_VERSION").parse()?;
    for (file, version) in versions::written(&root())? {
        assert_eq!(version, crates, "{file}: run `pixi run bump {crates}`");
    }
    Ok(())
}

#[test]
fn a_bump_writes_every_place() -> Result<(), String> {
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("versions");
    for (file, _) in versions::written(&root())? {
        let copy = scratch.join(file);
        std::fs::create_dir_all(copy.parent().ok_or("a file is in a directory")?)
            .map_err(|error| error.to_string())?;
        std::fs::copy(root().join(file), copy).map_err(|error| error.to_string())?;
    }
    let version: Version = "98.76.54".parse()?;
    versions::write(&scratch, version)?;
    for (file, written) in versions::written(&scratch)? {
        assert_eq!(written, version, "{file}");
    }
    Ok(())
}

#[test]
fn what_is_no_version_is_refused() {
    for text in ["", "1", "1.2", "1.2.3.4", "1.2.x", "v1.2.3", "1.2.-3"] {
        assert!(text.parse::<Version>().is_err(), "{text}");
    }
}
