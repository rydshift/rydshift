//! The sites of `std::env` that run in the oracle's own process: a variable's name or value that
//! is not UTF-8 as `vars` reads it, and a name the system refuses to set or remove. The
//! arguments' are the children's (`children.rs`).
use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;

use super::super::record_caught;

/// The name the probes set a variable of, which nothing else names.
const PROBED: &str = "RYDSHIFT_LOCATION_ORACLE_PROBE";

pub(super) fn record_sites() -> io::Result<()> {
    let invalid = OsStr::from_bytes(b"\xff");
    // SAFETY: the oracle reads and writes its environment from this thread alone.
    unsafe { std::env::set_var(PROBED, invalid) };
    record_caught("envVarsValue", || std::env::vars().for_each(drop))?;
    // SAFETY: as above.
    unsafe { std::env::remove_var(PROBED) };
    // SAFETY: as above.
    unsafe { std::env::set_var(invalid, "value") };
    record_caught("envVarsKey", || std::env::vars().for_each(drop))?;
    // SAFETY: as above.
    unsafe { std::env::remove_var(invalid) };
    record_caught("envSetVar", || {
        // SAFETY: as above.
        unsafe { std::env::set_var("a=b", "value") };
    })?;
    record_caught("envRemoveVar", || {
        // SAFETY: as above.
        unsafe { std::env::remove_var("") };
    })?;
    Ok(())
}
