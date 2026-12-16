//! What a back end keeps of each crate's addressed types beside its IR, which a crate that links it
//! reads to call its functions as it generated them.

use crate::symbol::CrateKey;

/// The file the back end `back_end` keeps the addressed types of the crate `key` in
/// (`places::Addressed`), beside the crate's IR.
fn addressed_file_name(key: CrateKey, back_end: &str) -> String {
    format!("lib-{:016x}.addressed-{back_end}", key.0)
}

/// Keeps `addressed`, of the crate `key` as `back_end` generated it, in `directory`.
pub fn write_addressed(
    directory: &std::path::Path,
    key: CrateKey,
    back_end: &str,
    addressed: &crate::places::Addressed,
) -> Result<(), String> {
    let path = directory.join(addressed_file_name(key, back_end));
    let bytes = crate::wire::to_vec(addressed)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    // The packages of a workspace generate a crate they share at once, and one reads what
    // another writes: each writes a file of its own and puts it in place whole.
    let partial = path.with_extension(format!(
        "addressed-{back_end}.{}.partial",
        std::process::id()
    ));
    // A crate that keeps no bodies is the first to write to the directory.
    std::fs::create_dir_all(directory)
        .and_then(|()| std::fs::write(&partial, bytes))
        .and_then(|()| std::fs::rename(&partial, &path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// The addressed types of the crate `key` as `back_end` generated it, kept in `directory`: none
/// where it kept none, as a crate generated before it read any addresses keeps none.
pub fn read_addressed(
    directory: &std::path::Path,
    key: CrateKey,
    back_end: &str,
) -> Result<crate::places::Addressed, String> {
    let path = directory.join(addressed_file_name(key, back_end));
    match std::fs::read(&path) {
        Ok(bytes) => crate::wire::from_slice(&bytes)
            .map_err(|error| format!("cannot read {}: {error}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(crate::places::Addressed::default())
        }
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}
