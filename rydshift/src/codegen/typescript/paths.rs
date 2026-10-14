//! Where each module's file goes, and how one file refers to another.

use std::path::{Component, Path, PathBuf};

use crate::ir::{Crate, CrateKind, Module};

/// The output file of a module. A library's root is `index.ts` and `a::b` is `a/b.ts`. A binary
/// `tool` is `bin/tool.ts` with its modules under `bin/tool/`, so a package's library and
/// binaries never collide.
pub fn module_file(krate: &Crate, module: &Module) -> PathBuf {
    let mut path = match krate.kind {
        CrateKind::Binary { .. } => PathBuf::from("bin").join(&krate.name),
        CrateKind::Library if module.path.is_empty() => PathBuf::from("index"),
        CrateKind::Library => PathBuf::new(),
    };
    for segment in &module.path {
        path.push(segment);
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

    use super::relative_specifier;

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
