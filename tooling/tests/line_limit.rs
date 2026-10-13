//! No source file is over 500 lines: a file that would pass it becomes a directory module
//! with one concern per file.

use std::path::Path;
use std::process::Command;

const LIMIT: usize = 500;
const SOURCES: [&str; 5] = ["rs", "ts", "js", "mjs", "svelte"];
/// A fixture is one program and stays one file.
const FIXTURES: &str = "fixtures/";
/// A class is not split: the iterator and the adapters that extend it.
const ITERATOR: &str = "mirror/typescript/src/iter/iter.ts";

#[test]
fn no_source_file_exceeds_the_line_limit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let listing = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(&root)
        .output()
        .expect("git lists the files of the repository");
    assert!(listing.status.success(), "git ls-files failed");
    let mut over = Vec::new();
    for file in String::from_utf8_lossy(&listing.stdout).lines() {
        let is_source = Path::new(file)
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| SOURCES.contains(&extension));
        if !is_source || file.starts_with(FIXTURES) || file == ITERATOR {
            continue;
        }
        // A file git lists and the tree no longer has was deleted and not yet committed.
        let Ok(content) = std::fs::read_to_string(root.join(file)) else {
            continue;
        };
        let lines = content.lines().count();
        if lines > LIMIT {
            over.push(format!("{file}: {lines} lines"));
        }
    }
    assert!(over.is_empty(), "over {LIMIT} lines:\n{}", over.join("\n"));
}
