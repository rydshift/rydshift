//! Everything published is of one version, which `pixi run bump` writes.

use std::path::Path;

#[path = "../src/versions.rs"]
mod versions;

use versions::Version;

#[test]
fn every_place_has_the_crates_version() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let crates: Version = env!("CARGO_PKG_VERSION").parse()?;
    for (file, version) in versions::written(&root)? {
        assert_eq!(version, crates, "{file}: run `pixi run bump {crates}`");
    }
    Ok(())
}
