//! The fixture modules of a fixture package, as its `lib.rs` declares them: read by the build
//! script, which writes the probe's entries, and by the runner, for a suite it only compiles.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

pub fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub fn is_identifier(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic())
        && characters.all(|character| character == '_' || character.is_ascii_alphanumeric())
}

/// The fixture modules a fixture package's `lib.rs` declares, `pub mod <name>;` each.
pub fn fixture_modules(lib_source: &str, lib_path: &Path) -> io::Result<Vec<String>> {
    let mut modules = Vec::new();
    let mut seen = BTreeSet::new();

    for (line_number, line) in (1_usize..).zip(lib_source.lines()) {
        let trimmed = line.trim();
        let Some(remainder) = trimmed.strip_prefix("pub mod ") else {
            continue;
        };
        let Some(name) = remainder.strip_suffix(';') else {
            return Err(invalid_data(format!(
                "{}:{}: fixture module declaration must end with `;`",
                lib_path.display(),
                line_number
            )));
        };
        if !is_identifier(name) {
            return Err(invalid_data(format!(
                "{}:{}: invalid fixture module name `{name}`",
                lib_path.display(),
                line_number
            )));
        }
        if !seen.insert(name.to_owned()) {
            return Err(invalid_data(format!(
                "{}:{}: duplicate fixture module `{name}`",
                lib_path.display(),
                line_number
            )));
        }
        modules.push(name.to_owned());
    }

    if modules.is_empty() {
        return Err(invalid_data(format!(
            "{} contains no `pub mod <name>;` fixture declarations",
            lib_path.display()
        )));
    }
    Ok(modules)
}
