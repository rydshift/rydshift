//! Where the panics of an island's standard library are reported: where the toolchain's own are.
//! Code compiled with the library is named as rustc's build named it, and code the island
//! instantiates from where the toolchain's source of it is, which rustc finds in its sysroot.

use std::path::Path;

use rydshift_ir::std_sites::{COMMIT, SiteFile, location};
use rydshift_ir::symbol::StdPanicSite;

use super::super::super::toolchain::Toolchain;

/// Where rustc's build reads the crates the standard library depends on.
const REGISTRY: &str = "/cargo/registry/";

/// The flags that name the files of the standard library at `library`, compiled from there, as
/// rustc's own build names them. Rustc takes the last flag that matches a path, and the library's
/// own files, named below where it is compiled, match the first alone.
pub(super) fn flags(library: &Path) -> Vec<String> {
    let own = format!("--remap-path-prefix==/rustc/{COMMIT}/library");
    let vendored = registry().map(|registry| {
        format!(
            "--remap-path-prefix={}={registry}",
            library.join("vendor").display()
        )
    });
    std::iter::once(own).chain(vendored).collect()
}

/// The directory rustc's build keeps the standard library's dependencies in, as a panic inside
/// one names it.
fn registry() -> Option<String> {
    StdPanicSite::all().find_map(|site| {
        let (SiteFile::Compiled(file) | SiteFile::Library(file), _, _) = location(site);
        let (index, _) = file.strip_prefix(REGISTRY)?.split_once('/')?;
        Some(format!("{REGISTRY}{index}"))
    })
}

/// Links the toolchain's source of the standard library into `sysroot`, where rustc looks for it
/// and names each file of the library from where the link leads.
pub(super) fn link_source(toolchain: &Toolchain, sysroot: &Path) -> Result<(), String> {
    let library = toolchain.library();
    let Some(source) = library.parent() else {
        return Err(format!("{} is in no directory", library.display()));
    };
    let directory = sysroot.join("lib").join("rustlib").join("src");
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    let link = directory.join("rust");
    std::os::unix::fs::symlink(source, &link)
        .map_err(|error| format!("cannot link {}: {error}", link.display()))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::flags;

    #[test]
    fn the_library_and_what_it_depends_on_are_named_as_rustcs_build_names_them() {
        let flags = flags(Path::new("/kept/library"));
        assert_eq!(flags.len(), 2);
        assert!(flags[0].starts_with("--remap-path-prefix==/rustc/"));
        assert!(flags[0].ends_with("/library"));
        assert!(flags[1].starts_with("--remap-path-prefix=/kept/library/vendor=/cargo/registry/"));
    }
}
