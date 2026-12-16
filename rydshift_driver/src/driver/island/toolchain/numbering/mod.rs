//! An island's C library and `libc` crate, numbered as the target the program is compiled for
//! numbers its C library: the island's code reads an error, a flag or a family as the program
//! does. WASI and the host number them as WASI does, so the C library translates at each call
//! into either (`edits`, `translation`), and the standard library at each error WASI's own
//! bindings give. The sources are made once for each numbering, from the WASI ones.

mod edits;
mod rewrite;
mod translation;
mod values;

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use rydshift_ir::island::numbering::{Family, LibcName, Numbering};

use super::host_errors::{ERRORS, read, under, write};
use super::{copied, made_whole, unchecked, vendored};
pub(in crate::driver::island) use rewrite::libc_constants;
use values::{IslandValues, island_value, literal};

/// The file beside an island's target specification that holds the value its C library gives
/// each name, which a crate's own copy of the `libc` crate takes.
const NUMBERING_FILE: &str = "numbering.json";

/// Where wasi-libc's headers define the names, every copy of them.
const HEADERS: [&[&str]; 4] = [
    &["libc-bottom-half", "headers"],
    &["libc-top-half", "musl", "include"],
    &["libc-top-half", "musl", "arch", "wasm32"],
    &["libc-top-half", "musl", "arch", "generic"],
];

/// The files of the `libc` crate that define the names for WASI.
const LIBC: [&[&str]; 2] = [&["src", "wasi", "mod.rs"], &["src", "wasi", "p2.rs"]];

/// Hashes what the numbered sources are made with, beside what each numbering gives them.
pub(super) fn hash_numbering(hasher: &mut impl Hasher) {
    (
        edits::EDITS,
        edits::POSIX_HEADER,
        edits::ASSERTIONS,
        translation::HEADER,
        translation::SOURCE,
        HEADERS,
        LIBC,
    )
        .hash(hasher);
}

/// The sources of `sources` numbered as `numbering` says, made once under `kept`.
pub(super) fn numbered_sources(
    sources: &Path,
    kept: &Path,
    numbering: &Numbering,
) -> Result<PathBuf, String> {
    let island = numbering.island();
    let mut hasher = DefaultHasher::new();
    island.hash(&mut hasher);
    let numbered = kept.join(format!("sources-{:016x}", hasher.finish()));
    made_whole(&numbered, |partial| {
        let libc = partial.join("wasi-libc");
        copied(&sources.join("wasi-libc"), &libc)?;
        numbered_libc(&libc, &island)?;
        let library = partial.join("library");
        copied(&sources.join("library"), &library)?;
        numbered_library(&library, &island)
    })?;
    Ok(numbered)
}

/// The island's value of each name, by name, as a crate's copy of the `libc` crate reads them.
pub(super) fn write_numbering(root: &Path, numbering: &Numbering) -> Result<(), String> {
    let values: Vec<(&str, i64)> = numbering
        .island()
        .iter()
        .map(|(name, value)| (name.name(), *value))
        .collect();
    let text = serde_json::to_string(&values)
        .map_err(|error| format!("cannot write the island's numbering: {error}"))?;
    write(&root.join(NUMBERING_FILE), &text)
}

/// The island's values `specification`, an island's target specification, has beside it.
pub(in crate::driver::island) fn read_numbering(
    specification: &Path,
) -> Result<Vec<(LibcName, i64)>, String> {
    let file = specification
        .parent()
        .unwrap_or(Path::new("."))
        .join(NUMBERING_FILE);
    let values: Vec<(String, i64)> = serde_json::from_str(&read(&file)?)
        .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
    values
        .into_iter()
        .map(|(name, value)| match LibcName::parse(&name) {
            Some(name) => Ok((name, value)),
            None => Err(format!(
                "rydshift: {} numbers `{name}`, which no island numbers",
                file.display()
            )),
        })
        .collect()
}

/// Numbers the wasi-libc of `libc` as `island` says.
fn numbered_libc(libc: &Path, island: &IslandValues) -> Result<(), String> {
    edits::edited(libc)?;
    for directory in HEADERS {
        rewritten_headers(&under(libc, directory), island)?;
    }
    // Each value of a file's flags is WASI's past the translation of the flags given.
    for parts in [&edits::OPENAT, &edits::FCNTL] {
        let file = under(libc, parts);
        let source = rewrite::words(&read(&file)?, |word| {
            LibcName::parse(word)
                .filter(|name| name.family() == Family::OpenFlag)
                .map(|name| format!("__RYDSHIFT_WASI_{}", name.name()))
        });
        write(&file, &source)?;
    }
    let bottom = libc.join("libc-bottom-half");
    let header = bottom
        .join("headers")
        .join("private")
        .join(translation::HEADER);
    write(&header, &translation::header())?;
    write(
        &bottom.join("sources").join(translation::SOURCE),
        &translation::source(island),
    )
}

/// Gives each header under `directory` the island's values.
fn rewritten_headers(directory: &Path, island: &IslandValues) -> Result<(), String> {
    let entries = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        if kind.is_dir() {
            rewritten_headers(&path, island)?;
        } else if path.extension().is_some_and(|extension| extension == "h") {
            let text = read(&path)?;
            let numbered = rewrite::header(&text, island);
            if numbered != text {
                write(&path, &numbered)?;
            }
        }
    }
    Ok(())
}

/// Numbers the standard library of `library` as `island` says: its `libc` crate's names, and the
/// errors WASI's own bindings give.
fn numbered_library(library: &Path, island: &IslandValues) -> Result<(), String> {
    let libc = vendored(library, "libc")?;
    for parts in LIBC {
        let file = under(&libc, parts);
        write(&file, &libc_constants(&read(&file)?, island))?;
    }
    unchecked(&libc)?;
    let file = under(library, &ERRORS);
    let mut source = read(&file)?;
    source.push_str(&target_code(island));
    write(&file, &source)
}

/// `target_code`, which gives the island's number of each error WASI numbers.
fn target_code(island: &IslandValues) -> String {
    let mut text = String::from(
        "\n/// The island's number of WASI's error `wasi`, which is the number the program's target gives it.\npub fn target_code(wasi: i32) -> i32 {\n    match wasi {\n",
    );
    let mut seen = Vec::new();
    for name in LibcName::ALL
        .iter()
        .filter(|name| name.family() == Family::Errno)
    {
        if seen.contains(&name.wasi()) {
            continue;
        }
        seen.push(name.wasi());
        text.push_str(&format!(
            "        {} => {},\n",
            name.wasi(),
            literal(Family::Errno, island_value(island, *name))
        ));
    }
    text.push_str("        other => other,\n    }\n}\n");
    text
}
