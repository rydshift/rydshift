//! The fixture modules a run's modules reach through `crate::` paths, those its binaries name
//! through the library's, and those the suite's `rydshift.toml` names, which a build of only some
//! of a suite has to hold beside them, as it holds the private modules they share.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::arguments::RunnerError;
use super::fixtures::declared_modules;
use super::suites::{Run, Suite};

/// The identifier `text` starts with, where it starts with one.
fn leading_identifier(text: &str) -> Option<String> {
    let segment: String = text
        .trim_start()
        .chars()
        .take_while(|character| character.is_alphanumeric() || *character == '_')
        .collect();
    (!segment.is_empty()).then_some(segment)
}

/// The first segment of each path `source` names after `<root>::`, of a `{..}` group's each item
/// too: `crate::` in a module, the library's name in a binary and in the settings, which name the
/// crate's items and modules in `[island]` and `[translation.modules]`. A longer name that ends
/// in the root's is not it.
fn root_paths(source: &str, root: &str) -> BTreeSet<String> {
    let prefix = format!("{root}::");
    let mut named = BTreeSet::new();
    for (found, _) in source.match_indices(&prefix) {
        let bounded = source
            .get(..found)
            .and_then(|before| before.chars().last())
            .is_none_or(|character| !character.is_alphanumeric() && character != '_');
        let Some(rest) = source.get(found.saturating_add(prefix.len())..) else {
            continue;
        };
        if !bounded {
            continue;
        }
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

/// The fixture modules of `suite` that `modules` reach through `crate::` paths, those its
/// `binaries` name through the library's paths, and those its settings name, which a build
/// without them rejects, each module reached reaching on in turn, none of `modules` themselves.
pub(super) fn reached_modules(
    root: &Path,
    suite: &Suite,
    modules: &[String],
    binaries: &[String],
) -> Result<Vec<String>, RunnerError> {
    // A suite of binaries alone has no library whose modules they could name.
    if suite.run == Run::Binaries || (modules.is_empty() && binaries.is_empty()) {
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
    let krate = suite.package.replace('-', "_");
    let settings = root.join(suite.directory).join("rydshift.toml");
    if settings.is_file() {
        let text = fs::read_to_string(&settings).map_err(|error| {
            RunnerError::io(format!("failed to read {}", settings.display()), error)
        })?;
        for named in root_paths(&text, &krate) {
            reach(named, &mut pending);
        }
    }
    for binary in binaries {
        let path = source.join("bin").join(format!("{binary}.rs"));
        let text = fs::read_to_string(&path).map_err(|error| {
            RunnerError::io(format!("failed to read {}", path.display()), error)
        })?;
        for named in root_paths(&text, &krate) {
            reach(named, &mut pending);
        }
    }
    while let Some(module) = pending.pop() {
        for text in module_sources(&source, &module)? {
            for named in root_paths(&text, "crate") {
                reach(named, &mut pending);
            }
        }
    }
    Ok(reached.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::root_paths;

    fn named(source: &str) -> Vec<String> {
        root_paths(source, "crate").into_iter().collect()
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
            root_paths(settings, "held").into_iter().collect::<Vec<_>>(),
            ["aside", "decisions"]
        );
    }

    #[test]
    fn a_binary_names_the_modules_of_the_library_it_uses() {
        let binary = "use testground::kit::Loud;\nuse testground::{shapes::Shape, values};\nuse other_testground::gone;\n";
        assert_eq!(
            root_paths(binary, "testground")
                .into_iter()
                .collect::<Vec<_>>(),
            ["kit", "shapes", "values"]
        );
    }

    #[test]
    fn a_source_without_crate_paths_names_nothing() {
        assert!(named("use std::fmt::Debug;\nfn main() {}").is_empty());
    }
}
