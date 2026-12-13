//! The sources an analysis depends on, hashed as the compiler reads them: a comment or a blank
//! line changes no analysis, so neither changes the hash.

use std::hash::{DefaultHasher, Hash};
use std::path::{Path, PathBuf};

/// The files under the driver's `src/` that run around the analysis, the build's own and the
/// island's: no crate's session runs one, so a change to one leaves what was analysed as it is.
pub const AROUND: [&str; 32] = [
    "driver/build/mod.rs",
    "driver/build/check.rs",
    "driver/build/package.rs",
    "driver/build/settings.rs",
    "driver/config.rs",
    "driver/dependencies.rs",
    "driver/freshness.rs",
    "driver/jobs.rs",
    "driver/kept.rs",
    "driver/messages.rs",
    "driver/metadata.rs",
    "driver/resume.rs",
    "driver/resume/tests.rs",
    "driver/roles.rs",
    "driver/island/binary.rs",
    "driver/island/build.rs",
    "driver/island/cache.rs",
    "driver/island/coherence.rs",
    "driver/island/copies.rs",
    "driver/island/dep_info.rs",
    "driver/island/exports.rs",
    "driver/island/panics.rs",
    "driver/island/patched/mod.rs",
    "driver/island/patched/crates.rs",
    "driver/island/program.rs",
    "driver/island/random.rs",
    "driver/island/session.rs",
    "driver/island/shared.rs",
    "driver/island/target.rs",
    "driver/island/units.rs",
    "driver/island/wasmtime_platform.rs.txt",
    "driver/island/written.rs",
];

/// The directory of the island's toolchain under the driver's `src/`, and its files the analysis
/// reads: the specification of a widened target, which checks a back end's.
pub const ISLAND_TOOLCHAIN: &str = "driver/island/toolchain";
pub const ISLAND_TOOLCHAIN_READ: [&str; 2] = [
    "driver/island/toolchain/mod.rs",
    "driver/island/toolchain/spec.rs",
];

/// Whether `relative`, a path under the driver's `src/` with `/` between its parts, is read by
/// an analysis.
pub fn analysed(relative: &str) -> bool {
    if AROUND.contains(&relative) {
        return false;
    }
    !relative.starts_with(ISLAND_TOOLCHAIN) || ISLAND_TOOLCHAIN_READ.contains(&relative)
}

/// `source`, Rust, without its comments, blank lines or trailing whitespace; a string or
/// character literal is kept whole, whatever it holds.
pub fn without_comments(source: &str) -> String {
    let mut kept = String::with_capacity(source.len());
    let mut characters = source.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '/' if characters.peek() == Some(&'/') => {
                while characters.peek().is_some_and(|next| *next != '\n') {
                    characters.next();
                }
            }
            '/' if characters.peek() == Some(&'*') => {
                characters.next();
                let mut depth = 1_usize;
                while depth > 0 {
                    match characters.next() {
                        Some('*') if characters.peek() == Some(&'/') => {
                            characters.next();
                            depth = depth.saturating_sub(1);
                        }
                        Some('/') if characters.peek() == Some(&'*') => {
                            characters.next();
                            depth = depth.saturating_add(1);
                        }
                        Some(_) => {}
                        None => break,
                    }
                }
            }
            'r' if matches!(characters.peek(), Some('#' | '"')) => {
                kept.push(character);
                let mut hashes = 0_usize;
                while characters.peek() == Some(&'#') {
                    characters.next();
                    kept.push('#');
                    hashes = hashes.saturating_add(1);
                }
                if characters.peek() == Some(&'"') {
                    characters.next();
                    kept.push('"');
                    raw_string(&mut characters, &mut kept, hashes);
                }
            }
            '"' => {
                kept.push('"');
                while let Some(inside) = characters.next() {
                    kept.push(inside);
                    match inside {
                        '\\' => {
                            if let Some(escaped) = characters.next() {
                                kept.push(escaped);
                            }
                        }
                        '"' => break,
                        _ => {}
                    }
                }
            }
            '\'' => {
                kept.push('\'');
                character_literal(&mut characters, &mut kept);
            }
            other => kept.push(other),
        }
    }
    kept.lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .fold(String::with_capacity(kept.len()), |mut text, line| {
            text.push_str(line);
            text.push('\n');
            text
        })
}

/// Copies the rest of a raw string closed by `"` and `hashes` of `#`.
fn raw_string(
    characters: &mut std::iter::Peekable<std::str::Chars<'_>>,
    kept: &mut String,
    hashes: usize,
) {
    while let Some(inside) = characters.next() {
        kept.push(inside);
        if inside != '"' {
            continue;
        }
        let mut closing = 0_usize;
        while closing < hashes && characters.peek() == Some(&'#') {
            characters.next();
            kept.push('#');
            closing = closing.saturating_add(1);
        }
        if closing == hashes {
            return;
        }
    }
}

/// Copies the rest of a character literal after its `'`; a lifetime, which has no closing `'`,
/// is left for the rest of the source.
fn character_literal(characters: &mut std::iter::Peekable<std::str::Chars<'_>>, kept: &mut String) {
    let mut ahead = characters.clone();
    match ahead.next() {
        Some('\\') => {
            while let Some(inside) = characters.next() {
                kept.push(inside);
                if inside == '\\' {
                    if let Some(escaped) = characters.next() {
                        kept.push(escaped);
                    }
                } else if inside == '\'' {
                    return;
                }
            }
        }
        Some(_) if ahead.next() == Some('\'') => {
            for _ in 0..2 {
                if let Some(inside) = characters.next() {
                    kept.push(inside);
                }
            }
        }
        Some(_) | None => {}
    }
}

/// Every file under `root`, sorted, each with its path under `root` with `/` between its parts.
pub fn files(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut found = Vec::new();
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        let entries = std::fs::read_dir(&directory)
            .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
            let path = entry.path();
            let kind = entry
                .file_type()
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            if kind.is_dir() {
                directories.push(path);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .map_err(|error| format!("cannot name {}: {error}", path.display()))?
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                found.push((relative, path));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Hashes the file at `path`, named `name`: Rust as `without_comments` reads it, any other file
/// as it is.
pub fn hash_file(name: &str, path: &Path, hasher: &mut DefaultHasher) -> Result<(), String> {
    name.hash(hasher);
    let bytes =
        std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    if name.ends_with(".rs") {
        let text = String::from_utf8(bytes)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        without_comments(&text).hash(hasher);
    } else {
        bytes.hash(hasher);
    }
    Ok(())
}
