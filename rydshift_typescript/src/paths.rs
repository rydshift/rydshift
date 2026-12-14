//! Where each module's file goes, and how one file refers to another.

use std::path::{Component, Path, PathBuf};

use rydshift_ir::{Crate, CrateKind, Linked, Module, Origin};

use crate::decisions::Imports;

/// The names a library's root module, its binaries and its dependencies take at the top of the
/// output.
const TAKEN_AT_TOP: [&str; 3] = ["index", "bin", "deps"];

/// The name a library's top-level module `segment` has in the output: one more underscore when,
/// without its trailing ones, it is a name the root module, the binaries or the dependencies
/// take, so `index` is `index_` and a module that is `index_` in Rust is `index__`.
pub fn top_level_name(segment: &str) -> String {
    if TAKEN_AT_TOP.contains(&segment.trim_end_matches('_')) {
        format!("{segment}_")
    } else {
        segment.to_owned()
    }
}

/// Where a module of a crate, or of a crate it links, is.
pub enum ModuleLocation {
    /// A file of the output.
    File(PathBuf),
    /// A module of a published package: its root, or the module at `path` in it.
    Published {
        specifier: String,
        path: Option<String>,
    },
}

/// The directory of the output a crate's generated code is in: the output itself for the
/// package's, `deps/<directory>` for a dependency generated in the build, none for one that is
/// published.
fn crate_root(origin: &Origin) -> Option<PathBuf> {
    match origin {
        Origin::Package { .. } => Some(PathBuf::new()),
        Origin::Dependency { directory } => Some(PathBuf::from("deps").join(directory)),
        Origin::Published(_) => None,
    }
}

/// Where a module is in its crate's code. A library's root is `index.ts` and `a::b` is `a/b.ts`.
/// A binary `tool` is `bin/tool.ts` with its modules under `bin/tool/`, and a library's
/// top-level module named as either is renamed (`top_level_name`), so a package's library and
/// binaries never collide.
fn module_path(binary: Option<&str>, module: &Module) -> PathBuf {
    let mut path = match binary {
        Some(name) => PathBuf::from("bin").join(name),
        None if module.path.is_empty() => PathBuf::from("index"),
        None => PathBuf::new(),
    };
    for (index, segment) in module.path.iter().enumerate() {
        if index == 0 && binary.is_none() {
            path.push(top_level_name(segment));
        } else {
            path.push(segment);
        }
    }
    path.set_extension("ts");
    path
}

/// Where a module of `krate`, or of a crate it links, is. A linked crate is a library.
pub fn module_location(krate: &Crate, module: &Module) -> ModuleLocation {
    let (origin, binary) = if module.id.krate == krate.key {
        let binary = match krate.kind {
            CrateKind::Library => None,
            CrateKind::Binary { .. } => Some(krate.name.as_str()),
        };
        (&krate.origin, binary)
    } else {
        match krate.linked_crate(module.id.krate) {
            Some(linked) => (&linked.origin, None),
            None => (&krate.origin, None),
        }
    };
    let path = module_path(binary, module);
    match (crate_root(origin), origin) {
        (Some(root), _) => ModuleLocation::File(root.join(path)),
        (None, Origin::Published(release)) => ModuleLocation::Published {
            specifier: release.specifier.clone(),
            path: (!module.path.is_empty())
                .then(|| path.with_extension("").to_string_lossy().into_owned()),
        },
        (None, Origin::Package { .. } | Origin::Dependency { .. }) => ModuleLocation::File(path),
    }
}

/// The output file of a module of the crate being generated.
pub fn module_file(krate: &Crate, module: &Module) -> PathBuf {
    let root = crate_root(&krate.origin).unwrap_or_default();
    let binary = match krate.kind {
        CrateKind::Library => None,
        CrateKind::Binary { .. } => Some(krate.name.as_str()),
    };
    root.join(module_path(binary, module))
}

/// The module a worker running `entry`, a function of `module`, loads: beside the module, which
/// it imports `entry` from. Named for the module's file and the function.
pub fn worker_file(krate: &Crate, module: &Module, entry: &str) -> PathBuf {
    let file = module_file(krate, module);
    let stem = file
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    file.with_file_name(format!("{stem}.worker.{entry}.ts"))
}

/// `specifier`, a module's `.ts` file, as the output's modules name one another: by the file, by
/// the `.js` file it is compiled to, or by its path alone.
pub fn styled(specifier: String, imports: Imports) -> String {
    match (imports, specifier.strip_suffix(".ts")) {
        (Imports::Js, Some(path)) => format!("{path}.js"),
        (Imports::None, Some(path)) => path.to_owned(),
        (Imports::Ts, _) | (Imports::Js | Imports::None, None) => specifier,
    }
}

/// `styled`, for the address a worker is started from, which names a file: with no extension
/// in its imports, the output's modules are bundled, which find a worker by its `.ts` file.
pub fn styled_address(specifier: String, imports: Imports) -> String {
    match imports {
        Imports::Js => styled(specifier, imports),
        Imports::Ts | Imports::None => specifier,
    }
}

/// The specifier the file `from` imports a module of `krate`, or of a crate it links, by, in
/// the program's style of `imports`.
pub fn import_specifier(from: &Path, krate: &Crate, module: &Module, imports: Imports) -> String {
    match module_location(krate, module) {
        ModuleLocation::File(file) => styled(relative_specifier(from, &file), imports),
        ModuleLocation::Published {
            specifier,
            path: None,
        } => specifier,
        ModuleLocation::Published {
            specifier,
            path: Some(path),
        } => format!("{specifier}/{path}"),
    }
}

/// The module that loads a crate's island: beside the crate's root module, under a name no
/// Rust module can have.
pub fn island_loader_file(krate: &Crate) -> PathBuf {
    let root = crate_root(&krate.origin).unwrap_or_default();
    let directory = match krate.kind {
        CrateKind::Binary { .. } => root.join("bin"),
        CrateKind::Library => root,
    };
    directory.join(format!("{}.island.ts", krate.name))
}

/// The module that sets a crate's table of the standard library's panic locations: beside the
/// module that loads its island.
pub fn std_locations_file(krate: &Crate) -> PathBuf {
    island_loader_file(krate).with_file_name(format!("{}.std-locations.ts", krate.name))
}

/// The module that sets the program's table of layouts generic code is handed from it, which
/// the module of panic locations imports first.
pub fn tabled_layouts_file(krate: &Crate) -> PathBuf {
    island_loader_file(krate).with_file_name(format!("{}.tabled-layouts.ts", krate.name))
}

/// The modules of the crate that declare a payload of an `io::Error` its island may give back
/// as its value, each once, which register how to copy the error object of one.
pub fn payload_modules(krate: &Crate) -> Vec<&Module> {
    krate
        .modules
        .iter()
        .filter(|module| {
            krate.island_payloads.iter().any(|payload| {
                krate
                    .symbols
                    .get(payload.symbol)
                    .is_some_and(|symbol| symbol.module == module.id)
            })
        })
        .collect()
}

/// The module that loads every module of a crate that registers something a worker's message
/// can name, and the same module of each crate it links: beside the module that loads its
/// island. A worker loads it, so whatever a message names is registered on its side too.
pub fn registrations_file(krate: &Crate) -> PathBuf {
    island_loader_file(krate).with_file_name(format!("{}.registrations.ts", krate.name))
}

/// The specifier the file `from` imports the module `name` of `linked`, a crate the crate being
/// generated links, by: one beside its root module, as its registrations or its island's loader.
pub fn linked_crate_specifier(
    from: &Path,
    linked: &Linked,
    name: &str,
    imports: Imports,
) -> String {
    match (crate_root(&linked.origin), &linked.origin) {
        (Some(root), _) => styled(
            relative_specifier(from, &root.join(format!("{name}.ts"))),
            imports,
        ),
        (None, Origin::Published(release)) => format!("{}/{name}", release.specifier),
        (None, Origin::Package { .. } | Origin::Dependency { .. }) => styled(
            relative_specifier(from, Path::new(&format!("{name}.ts"))),
            imports,
        ),
    }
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
        assert_eq!(top_level_name("deps"), "deps_");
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

    #[test]
    fn a_module_is_named_by_its_file_its_compiled_file_or_its_path() {
        use crate::decisions::Imports;

        use super::{styled, styled_address};
        let specifier = || "../a/b.ts".to_owned();
        assert_eq!(styled(specifier(), Imports::Ts), "../a/b.ts");
        assert_eq!(styled(specifier(), Imports::Js), "../a/b.js");
        assert_eq!(styled(specifier(), Imports::None), "../a/b");
        // What is no module is named as it is.
        assert_eq!(
            styled("./codec.wasm".to_owned(), Imports::Js),
            "./codec.wasm"
        );
        // A worker is started from a file, which a bundler finds by its own.
        assert_eq!(styled_address(specifier(), Imports::None), "../a/b.ts");
        assert_eq!(styled_address(specifier(), Imports::Js), "../a/b.js");
    }
}
