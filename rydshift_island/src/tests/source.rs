//! What the crate writes into an island of its own source: the features it turns on and every
//! file of the codec.

use std::{borrow::ToOwned, format, string::String, vec, vec::Vec};

#[test]
fn the_crate_turns_on_every_feature_an_island_does() {
    let attributes = include_str!("../lib.rs");
    for feature in crate::source::FEATURES {
        assert!(
            attributes.contains(&format!("        {feature},"))
                || attributes.contains(&format!("        {feature}\n")),
            "{feature}"
        );
    }
    let probe = include_str!("../../../tooling/island_probe/src/lib.rs");
    for feature in crate::source::FEATURES {
        assert!(probe.contains(feature), "{feature}");
    }
}

#[test]
fn the_island_is_written_every_file_of_the_codec() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/wire");
    // Every file at any depth, by its path from the codec's directory.
    let mut files: Vec<String> = Vec::new();
    let mut directories = vec![root.clone()];
    while let Some(directory) = directories.pop() {
        let entries = std::fs::read_dir(&directory);
        assert!(entries.is_ok(), "{}", directory.display());
        for entry in entries.into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                directories.push(path);
            } else if let Some(relative) = path
                .strip_prefix(&root)
                .ok()
                .and_then(|relative| relative.to_str())
            {
                files.push(relative.to_owned());
            }
        }
    }
    files.sort();
    let mut written: Vec<String> = crate::source::WIRE
        .iter()
        .map(|(path, _)| (*path).to_owned())
        .collect();
    written.sort();
    assert_eq!(written, files);
}

#[test]
fn the_codec_imports_by_paths_an_edition_2015_crate_resolves() {
    // A 2015 crate resolves a `use` from its root, so a path from the module itself is refused
    // there: each names `crate`, `self` or `super` first.
    for (path, text) in crate::source::WIRE {
        for line in text.lines() {
            let line = line.trim_start();
            let Some(imported) = line
                .strip_prefix("pub use ")
                .or_else(|| line.strip_prefix("pub(crate) use "))
                .or_else(|| line.strip_prefix("use "))
            else {
                continue;
            };
            assert!(
                ["crate::", "self::", "super::"]
                    .iter()
                    .any(|root| imported.starts_with(root)),
                "{path}: {line}"
            );
        }
    }
}

#[test]
fn the_codec_chains_no_lets_an_edition_2021_crate_refuses() {
    // The codec is compiled in the program's crate, at the program's edition.
    for (path, text) in crate::source::WIRE {
        let mut condition = false;
        for line in text.lines() {
            let line = line.trim_start();
            let chained = line.contains("&& let ")
                || (condition && line.starts_with("&&"))
                || ["if let ", "while let ", "} else if let "]
                    .iter()
                    .any(|start| line.starts_with(start) && line.contains(" && "));
            assert!(!chained, "{path}: {line}");
            condition = ["if let ", "while let ", "} else if let "]
                .iter()
                .any(|start| line.starts_with(start))
                && !line.ends_with('{');
        }
    }
}
