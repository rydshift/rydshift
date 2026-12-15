//! Every diagnostic the compiler can give a program is pinned: each `"rydshift: …"` message in
//! its source is either expected by a program of `tooling/fixtures/fail/`, or listed in
//! `diagnostics.txt` as one no program can reach (a defect of the compiler reported as one) or
//! one the environment causes (a missing tool, an unreadable file).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const PREFIX: &str = "rydshift: ";
const LISTED: &str = "tests/diagnostics.txt";
/// The crates of the compiler, whose sources give the diagnostics.
const COMPILER: [&str; 7] = [
    "cargo_rydshift",
    "rydshift_csharp",
    "rydshift_driver",
    "rydshift_ir",
    "rydshift_kotlin",
    "rydshift_swift",
    "rydshift_typescript",
];

#[test]
fn every_diagnostic_is_expected_by_a_program_or_listed() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut messages = BTreeSet::new();
    let mut sources = Vec::new();
    for krate in COMPILER {
        sources.extend(files(&root.join(krate).join("src"))?);
    }
    for file in sources {
        // A module of unit tests holds their inputs, as a directory or as one file.
        if file.components().any(|part| part.as_os_str() == "tests")
            || file.file_stem().is_some_and(|stem| stem == "tests")
        {
            continue;
        }
        let source = std::fs::read_to_string(&file).expect("a compiler source is readable");
        // A unit test's messages are its own inputs.
        let compiled = source.split("#[cfg(test)]").next().unwrap_or_default();
        messages.extend(literals(compiled));
    }
    let mut expected = Vec::new();
    for file in files(&root.join("tooling/fixtures/fail"))? {
        let source = std::fs::read_to_string(&file).expect("a reject fixture is readable");
        expected.extend(expectations(&source));
    }
    let listed_text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(LISTED))
        .expect("the list of diagnostics is readable");
    let listed: BTreeSet<&str> = listed_text
        .lines()
        .filter_map(|line| {
            line.strip_prefix("internal: ")
                .or_else(|| line.strip_prefix("environment: "))
        })
        .collect();
    let mut problems = Vec::new();
    for message in &messages {
        let pieces = fragments(message);
        let pinned = expected
            .iter()
            .any(|expectation| made_by(expectation, &pieces));
        match (pinned, listed.contains(message.as_str())) {
            (true, true) => problems.push(format!("listed, but a program expects it: {message}")),
            (false, false) => problems.push(format!("neither expected nor listed: {message}")),
            (true, false) | (false, true) => {}
        }
    }
    for message in &listed {
        if !messages.contains(*message) {
            problems.push(format!(
                "listed, but the compiler no longer has it: {message}"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    Ok(())
}

fn files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(next) = pending.pop() {
        let entries = std::fs::read_dir(&next)
            .map_err(|error| format!("cannot read {}: {error}", next.display()))?;
        for entry in entries {
            let path = entry
                .map_err(|error| format!("cannot read an entry of {}: {error}", next.display()))?
                .path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The string literals of `source` that start with the prefix, as written: escapes resolved,
/// format placeholders kept.
fn literals(source: &str) -> Vec<String> {
    let opening = format!("\"{PREFIX}");
    let mut found = Vec::new();
    let mut rest = source;
    while let Some(start) = rest.find(&opening) {
        // A message whose quote is escaped is text of the code the compiler writes out, which the
        // translated program gives, and no diagnostic of the compiler's.
        let written = rest
            .get(..start)
            .is_some_and(|before| before.ends_with('\\'));
        // Inside the literal, past its opening quote.
        let mut remaining = rest
            .get(start..)
            .and_then(|from| from.strip_prefix('"'))
            .unwrap_or_default();
        let mut text = String::new();
        loop {
            let mut characters = remaining.chars();
            match characters.next() {
                Some('"') | None => {
                    remaining = characters.as_str();
                    break;
                }
                Some('\\') => match characters.next() {
                    // A line continuation drops the break and the indentation after it.
                    Some('\n') => remaining = characters.as_str().trim_start(),
                    Some(escaped) => {
                        text.push(escaped);
                        remaining = characters.as_str();
                    }
                    None => remaining = characters.as_str(),
                },
                Some(other) => {
                    text.push(other);
                    remaining = characters.as_str();
                }
            }
        }
        if !written {
            found.push(text);
        }
        rest = remaining;
    }
    found
}

/// What the error expectations of a reject fixture expect a message to contain.
fn expectations(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| {
            let (_, comment) = line.split_once("//~")?;
            let comment = comment.trim_start_matches(['^', '?']);
            let text = comment.trim_start().strip_prefix("ERROR")?;
            Some(text.trim().to_owned())
        })
        .filter(|text| text.starts_with(PREFIX))
        .collect()
}

/// The literal text of a format string between its placeholders.
fn fragments(message: &str) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut current = String::new();
    let mut characters = message.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '{' | '}' if characters.peek() == Some(&character) => {
                characters.next();
                current.push(character);
            }
            '{' => {
                for inner in characters.by_ref() {
                    if inner == '}' {
                        break;
                    }
                }
                pieces.push(std::mem::take(&mut current));
            }
            other => current.push(other),
        }
    }
    pieces.push(current);
    pieces
}

/// Whether `expectation` starts a message the format string of `pieces` makes, each placeholder
/// standing for any text. An expectation may stop inside the text between placeholders, never
/// where a placeholder stops: what it names would then be anything at all. Where it stops inside
/// the text after a placeholder, the placeholder stands for no more of it than the message's own
/// text made, before the placeholder or after it, or the placeholder could stand for nearly all
/// of it.
fn made_by(expectation: &str, pieces: &[String]) -> bool {
    pieces.split_first().is_some_and(|(first, rest)| {
        matches_from(
            expectation,
            first,
            rest,
            Before {
                literal: 0,
                absorbed: None,
            },
        )
    })
}

/// What a piece of a message follows: how much of the expectation the message's own text made
/// before it, and how much the placeholder just before it stood for, where there is one.
#[derive(Clone, Copy)]
struct Before {
    literal: usize,
    absorbed: Option<usize>,
}

/// Whether `expectation` starts the message from the text `first`, then a placeholder and the
/// rest of `pieces`.
fn matches_from(expectation: &str, first: &str, rest: &[String], before: Before) -> bool {
    let bounded = before
        .absorbed
        .is_none_or(|absorbed| absorbed <= before.literal || absorbed <= expectation.len());
    if !expectation.is_empty() && first.starts_with(expectation) && bounded {
        return true;
    }
    let Some(after) = expectation.strip_prefix(first) else {
        return false;
    };
    let Some((next, remaining)) = rest.split_first() else {
        return after.is_empty();
    };
    let literal = before.literal.saturating_add(first.len());
    after
        .char_indices()
        .map(|(index, _)| index)
        .chain(std::iter::once(after.len()))
        .any(|split| {
            after.get(split..).is_some_and(|tail| {
                matches_from(
                    tail,
                    next,
                    remaining,
                    Before {
                        literal,
                        absorbed: Some(split),
                    },
                )
            })
        })
}
