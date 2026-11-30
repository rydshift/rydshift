//! The fixture modules a run's modules reach through `crate::` paths, and those the suite's
//! `rydshift.toml` names, which a build of only some of a suite has to hold beside them, as it
//! holds the private modules they share.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::arguments::RunnerError;
use super::fixtures::declared_modules;
use super::suites::Suite;

/// The identifier `text` starts with, where it starts with one.
fn leading_identifier(text: &str) -> Option<String> {
    let segment: String = text
        .trim_start()
        .chars()
        .take_while(|character| character.is_alphanumeric() || *character == '_')
        .collect();
    (!segment.is_empty()).then_some(segment)
}

/// The first segment of each path `settings` names after `<krate>::`, as `[island]` and
/// `[translation.modules]` name the crate's items and modules.
fn configured_paths(settings: &str, krate: &str) -> BTreeSet<String> {
    let prefix = format!("{krate}::");
    settings
        .match_indices(&prefix)
        .filter(|(found, _)| {
            settings
                .get(..*found)
                .and_then(|before| before.chars().last())
                .is_none_or(|character| !character.is_alphanumeric() && character != '_')
        })
        .filter_map(|(found, _)| {
            settings
                .get(found.saturating_add(prefix.len())..)
                .and_then(leading_identifier)
        })
        .collect()
}

/// The first segment of each path `source` names after `crate::`, of a `use crate::{..}` group's
/// each item too.
fn crate_paths(source: &str) -> BTreeSet<String> {
    let mut named = BTreeSet::new();
    let mut rest = source;
    while let Some(found) = rest.find("crate::") {
        rest = rest
            .get(found.saturating_add("crate::".len())..)
            .unwrap_or_default();
        let Some(group) = rest.strip_prefix('{') else {
            named.extend(leading_identifier(rest));
            continue;
        };
        let mut depth = 0_usize;
        let mut items = vec![String::new()];
        for character in group.chars() {
            match character {
                '}' if depth == 0 => break,
                ',' if depth == 0 => items.push(String::new()),
                '{' => depth = depth.saturating_add(1),
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
            if let Some(item) = items.last_mut()
                && character != ','
            {
                item.push(character);
            }
        }
        named.extend(items.iter().filter_map(|item| leading_identifier(item)));
    }
    named
}

/// The sources of the module `module` of the package whose sources are in `source`: its file,
/// and each file under its directory.
fn module_sources(source: &Path, module: &str) -> Result<Vec<String>, RunnerError> {
    let read = |path: &Path| {
        fs::read_to_string(path)
            .map_err(|error| RunnerError::io(format!("failed to read {}", path.display()), error))
    };
    let mut sources = vec![read(&source.join(format!("{module}.rs")))?];
    let mut directories = vec![source.join(module)];
    while let Some(directory) = directories.pop() {
        if !directory.is_dir() {
            continue;
        }
        let listing = fs::read_dir(&directory).map_err(|error| {
            RunnerError::io(format!("failed to list {}", directory.display()), error)
        })?;
        for entry in listing {
            let path = entry
                .map_err(|error| {
                    RunnerError::io(format!("failed to list {}", directory.display()), error)
                })?
                .path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                sources.push(read(&path)?);
            }
        }
    }
    Ok(sources)
}

/// The fixture modules of `suite` that `modules` reach through `crate::` paths, and those its
/// settings name, which a build without them rejects, each module reached reaching on in turn,
/// none of `modules` themselves.
pub(super) fn reached_modules(
    root: &Path,
    suite: &Suite,
    modules: &[String],
) -> Result<Vec<String>, RunnerError> {
    if modules.is_empty() {
        return Ok(Vec::new());
    }
    let declared = declared_modules(root, suite)?;
    let source = root.join(suite.directory).join("src");
    let mut reached: BTreeSet<String> = BTreeSet::new();
    let mut pending: Vec<String> = modules.to_vec();
    let mut reach = |named: String, pending: &mut Vec<String>| {
        if declared.contains_key(&named)
            && !modules.contains(&named)
            && reached.insert(named.clone())
        {
            pending.push(named);
        }
    };
    let settings = root.join(suite.directory).join("rydshift.toml");
    if settings.is_file() {
        let text = fs::read_to_string(&settings).map_err(|error| {
            RunnerError::io(format!("failed to read {}", settings.display()), error)
        })?;
        for named in configured_paths(&text, &suite.package.replace('-', "_")) {
            reach(named, &mut pending);
        }
    }
    while let Some(module) = pending.pop() {
        for text in module_sources(&source, &module)? {
            for named in crate_paths(&text) {
                reach(named, &mut pending);
            }
        }
    }
    Ok(reached.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::{configured_paths, crate_paths};

    fn named(source: &str) -> Vec<String> {
        crate_paths(source).into_iter().collect()
    }

    #[test]
    fn a_path_names_its_first_segment() {
        assert_eq!(named("use crate::hashers::recorded;"), ["hashers"]);
        assert_eq!(named("let x = crate::shapes::Shape::new();"), ["shapes"]);
    }

    #[test]
    fn a_group_names_each_item_first_segment() {
        assert_eq!(
            named("use crate::{hashers::recorded, shapes, values::{one, two}};"),
            ["hashers", "shapes", "values"]
        );
    }

    #[test]
    fn settings_name_the_first_segment_of_the_crate_paths() {
        let settings = "[island]\nfunctions = [\"held::aside::checksum\", \"other_held::kept\"]\n\n[translation.modules.\"held::decisions::bounds\"]\n";
        assert_eq!(
            configured_paths(settings, "held")
                .into_iter()
                .collect::<Vec<_>>(),
            ["aside", "decisions"]
        );
    }

    #[test]
    fn a_source_without_crate_paths_names_nothing() {
        assert!(named("use std::fmt::Debug;\nfn main() {}").is_empty());
    }
}
