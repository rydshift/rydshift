//! Where each module's file goes, and how one file refers to another.

use std::path::{Component, Path, PathBuf};

use crate::ir::{Crate, CrateKind, Module};

/// The names a library's root module and its binaries take at the top of the output.
const TAKEN_AT_TOP: [&str; 2] = ["index", "bin"];

/// The name a library's top-level module `segment` has in the output: one more underscore when,
/// without its trailing ones, it is a name the root module or the binaries take, so `index`
/// is `index_` and a module that is `index_` in Rust is `index__`.
pub fn top_level_name(segment: &str) -> String {
    if TAKEN_AT_TOP.contains(&segment.trim_end_matches('_')) {
        format!("{segment}_")
    } else {
        segment.to_owned()
    }
}

/// The output file of a module. A library's root is `index.ts` and `a::b` is `a/b.ts`. A binary
/// `tool` is `bin/tool.ts` with its modules under `bin/tool/`, and a library's top-level
/// module named as either is renamed (`top_level_name`), so a package's library and binaries
/// never collide. A module of the library a binary links is where the library writes it.
pub fn module_file(krate: &Crate, module: &Module) -> PathBuf {
    let library = match krate.kind {
        CrateKind::Library => true,
        CrateKind::Binary { .. } => krate.is_library_module(module.id),
    };
    let mut path = if !library {
        PathBuf::from("bin").join(&krate.name)
    } else if module.path.is_empty() {
        PathBuf::from("index")
    } else {
        PathBuf::new()
    };
    for (index, segment) in module.path.iter().enumerate() {
        if index == 0 && library {
            path.push(top_level_name(segment));
        } else {
            path.push(segment);
        }
    }
    path.set_extension("ts");
    path
}

/// The module that loads a crate's island: beside the crate's root module, under a name no
/// Rust module can have.
pub fn island_loader_file(krate: &Crate) -> PathBuf {
    let directory = match krate.kind {
        CrateKind::Binary { .. } => PathBuf::from("bin"),
        CrateKind::Library => PathBuf::new(),
    };
    directory.join(format!("{}.island.ts", krate.name))
}

/// The island's file, which is beside the module that loads it.
pub fn island_file_name(krate: &Crate) -> String {
    format!("{}.wasm", krate.name)
}

/// Where the island's file goes in the output.
pub fn island_file(krate: &Crate) -> PathBuf {
    island_loader_file(krate).with_file_name(island_file_name(krate))
}

/// The `./b.ts`-style specifier that names the file `to` from the file `from`.
pub fn relative_specifier(from: &Path, to: &Path) -> String {
    let from_directory: Vec<Component<'_>> = from
        .parent()
        .map(|parent| parent.components().collect())
        .unwrap_or_default();
    let target: Vec<Component<'_>> = to.components().collect();
    let shared = from_directory
        .iter()
        .zip(target.iter())
        .take_while(|(left, right)| left == right)
        .count();
    let mut parts: Vec<String> = from_directory
        .iter()
        .skip(shared)
        .map(|_| "..".to_string())
        .collect();
    parts.extend(
        target
            .iter()
            .skip(shared)
            .map(|component| component.as_os_str().to_string_lossy().into_owned()),
    );
    let joined = parts.join("/");
    if joined.starts_with("..") {
        joined
    } else {
        format!("./{joined}")
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{relative_specifier, top_level_name};

    #[test]
    fn a_library_module_named_as_the_root_or_the_binaries_is_renamed_one_to_one() {
        assert_eq!(top_level_name("index"), "index_");
        assert_eq!(top_level_name("index_"), "index__");
        assert_eq!(top_level_name("bin"), "bin_");
        assert_eq!(top_level_name("bin__"), "bin___");
        assert_eq!(top_level_name("indexes"), "indexes");
        assert_eq!(top_level_name("_index"), "_index");
    }

    #[test]
    fn names_siblings_children_and_parents() {
        assert_eq!(
            relative_specifier(Path::new("index.ts"), Path::new("a.ts")),
            "./a.ts"
        );
        assert_eq!(
            relative_specifier(Path::new("a.ts"), Path::new("a/b.ts")),
            "./a/b.ts"
        );
        assert_eq!(
            relative_specifier(Path::new("a/b.ts"), Path::new("index.ts")),
            "../index.ts"
        );
        assert_eq!(
            relative_specifier(Path::new("a/b.ts"), Path::new("c/d.ts")),
            "../c/d.ts"
        );
    }
}
