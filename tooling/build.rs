use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn is_identifier(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic())
        && characters.all(|character| character == '_' || character.is_ascii_alphanumeric())
}

fn fixture_modules(lib_source: &str, lib_path: &Path) -> io::Result<Vec<String>> {
    let mut modules = Vec::new();
    let mut seen = BTreeSet::new();

    for (line_index, line) in lib_source.lines().enumerate() {
        let trimmed = line.trim();
        let Some(remainder) = trimmed.strip_prefix("pub mod ") else {
            continue;
        };
        let Some(name) = remainder.strip_suffix(';') else {
            return Err(invalid_data(format!(
                "{}:{}: fixture module declaration must end with `;`",
                lib_path.display(),
                line_index + 1
            )));
        };
        if !is_identifier(name) {
            return Err(invalid_data(format!(
                "{}:{}: invalid fixture module name `{name}`",
                lib_path.display(),
                line_index + 1
            )));
        }
        if !seen.insert(name.to_owned()) {
            return Err(invalid_data(format!(
                "{}:{}: duplicate fixture module `{name}`",
                lib_path.display(),
                line_index + 1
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

fn fixture_entries(source: &str, source_path: &Path) -> io::Result<Vec<String>> {
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();

    for (line_index, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        let Some(signature) = trimmed.strip_prefix("pub fn ") else {
            continue;
        };
        let Some(open_parenthesis) = signature.find('(') else {
            continue;
        };
        let name = signature[..open_parenthesis].trim();
        if name != "main" && !name.starts_with("panic_case_") {
            continue;
        }
        if !is_identifier(name) {
            return Err(invalid_data(format!(
                "{}:{}: invalid fixture entry name `{name}`",
                source_path.display(),
                line_index + 1
            )));
        }
        let after_open = &signature[open_parenthesis + 1..];
        let Some(close_parenthesis) = after_open.find(')') else {
            return Err(invalid_data(format!(
                "{}:{}: fixture entry `{name}` must close its parameter list on the declaration line",
                source_path.display(),
                line_index + 1
            )));
        };
        if !after_open[..close_parenthesis].trim().is_empty() {
            return Err(invalid_data(format!(
                "{}:{}: fixture entry `{name}` must take zero arguments",
                source_path.display(),
                line_index + 1
            )));
        }
        if !seen.insert(name.to_owned()) {
            return Err(invalid_data(format!(
                "{}:{}: duplicate fixture entry `{name}`",
                source_path.display(),
                line_index + 1
            )));
        }
        entries.push(name.to_owned());
    }

    if !seen.contains("main") {
        return Err(invalid_data(format!(
            "{} must define `pub fn main()`",
            source_path.display()
        )));
    }
    entries.sort();
    entries.sort_by_key(|entry| if entry.as_str() == "main" { 0 } else { 1 });
    Ok(entries)
}

fn generate_dispatch(fixtures_root: &Path, output_path: &Path) -> io::Result<()> {
    let lib_path = fixtures_root.join("src/lib.rs");
    println!("cargo:rerun-if-changed={}", lib_path.display());
    let lib_source = fs::read_to_string(&lib_path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to read {}: {error}", lib_path.display()),
        )
    })?;
    let modules = fixture_modules(&lib_source, &lib_path)?;

    let mut generated = String::from("pub const ENTRIES: &[(&str, &str, fn())] = &[\n");
    for module in modules {
        let source_path = fixtures_root.join("src").join(format!("{module}.rs"));
        println!("cargo:rerun-if-changed={}", source_path.display());
        let source = fs::read_to_string(&source_path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("failed to read {}: {error}", source_path.display()),
            )
        })?;
        for entry in fixture_entries(&source, &source_path)? {
            generated.push_str(&format!(
                "    (\"{module}\", \"{entry}\", fixtures::{module}::{entry} as fn()),\n"
            ));
        }
    }
    generated.push_str("];\n");
    fs::write(output_path, generated).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to write {}: {error}", output_path.display()),
        )
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_directory = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let fixtures_root = manifest_directory.join("../fixtures");
    let output_directory = PathBuf::from(env::var("OUT_DIR")?);
    generate_dispatch(
        &fixtures_root,
        &output_directory.join("fixture_dispatch.rs"),
    )?;
    Ok(())
}
