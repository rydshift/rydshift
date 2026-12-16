//! What is checked of a native island before it is put beside the generated code: that the
//! static library defines what the manifests of the crates it holds ask for.

use std::collections::BTreeSet;

use rydshift_ir::backend::BuiltIsland;
use rydshift_ir::island::manifest::{Manifest, crate_key};
use rydshift_ir::island::shim::entry_exports;

use super::archive::defined_symbols;
use super::header::symbol;
use super::native::Native;

/// What is wrong with `island`.
pub(crate) fn check_island(island: &BuiltIsland<'_>) -> Result<(), String> {
    let defined = defined_symbols(island.bytes).map_err(|malformed| {
        format!(
            "rydshift: the island at {} cannot be read: {malformed}",
            island.path.display()
        )
    })?;
    check(island.held, &island.target.triple, &defined)
}

/// What is wrong with the island that defines `defined`, compiled for `triple`, when it is not
/// the one that holds the crates of `held`. The last of them is the crate it is built for.
fn check(held: &[&Manifest], triple: &str, defined: &BTreeSet<String>) -> Result<(), String> {
    let Some(built) = held.last() else {
        return Ok(());
    };
    let name = &built.crate_name;
    let native = Native::of_triple(triple).ok_or_else(|| {
        format!(
            "rydshift: the island of `{name}` is compiled for {triple}, which is no machine the Swift back end hosts islands on"
        )
    })?;
    for manifest in held {
        let entries = entry_exports(&crate_key(manifest.unit, &manifest.identity));
        let missing = manifest
            .exports
            .iter()
            .chain(&entries)
            .find(|export| !defined.contains(&symbol(native, export)));
        if let Some(export) = missing {
            return Err(format!(
                "rydshift: the island of `{name}` has no export `{export}`: what it reaches is not compiled for {triple}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use rydshift_ir::TableGroup;
    use rydshift_ir::island::manifest::{Manifest, Unit};
    use rydshift_ir::island::shim::entry_exports;
    use rydshift_ir::translation::Panics;

    use super::check;
    use crate::island::native::Native;

    const TRIPLE: &str = "aarch64-apple-darwin";

    fn manifest() -> Manifest {
        Manifest {
            features: Vec::new(),
            crate_name: "codec".to_owned(),
            identity: "codec".to_owned(),
            unit: Unit::Library,
            target: Native::MacArm.target(),
            threads: false,
            atomic_width: 64,
            table_group: TableGroup::Wide,
            numbering: rydshift_ir::island::numbering::Numbering::default(),
            overflow_checks: true,
            debug_assertions: true,
            panics: Panics::Throw,
            artifact: PathBuf::from("codec.island.a"),
            exports: vec!["rydshift:lib:codec:island:4".to_owned()],
            root: PathBuf::from("lib.rs"),
            injections: Vec::new(),
            tuples: std::collections::BTreeSet::new(),
            records: Vec::new(),
            hosted: Vec::new(),
            foreign: Vec::new(),
            trampolines: std::collections::BTreeMap::new(),
            output: Vec::new(),
            layouts: Vec::new(),
        }
    }

    /// The symbols of the exports of `key` and `exports`, as Mach-O names them.
    fn symbols(key: &str, exports: &[&str]) -> BTreeSet<String> {
        exports
            .iter()
            .map(|export| (*export).to_owned())
            .chain(entry_exports(key))
            .map(|export| format!("_{export}"))
            .collect()
    }

    #[test]
    fn the_island_asked_for_passes() {
        let defined = symbols("lib:codec", &["rydshift:lib:codec:island:4"]);
        assert_eq!(check(&[&manifest()], TRIPLE, &defined), Ok(()));
    }

    #[test]
    fn an_island_function_that_was_not_compiled_is_named() {
        let defined = symbols("lib:codec", &[]);
        assert_eq!(
            check(&[&manifest()], TRIPLE, &defined),
            Err("rydshift: the island of `codec` has no export `rydshift:lib:codec:island:4`: what it reaches is not compiled for aarch64-apple-darwin".to_owned())
        );
    }

    #[test]
    fn an_export_without_mach_o_s_underscore_is_not_the_export() {
        let defined: BTreeSet<String> = std::iter::once("rydshift:lib:codec:island:4".to_owned())
            .chain(
                entry_exports("lib:codec")
                    .into_iter()
                    .map(|export| format!("_{export}")),
            )
            .collect();
        assert!(check(&[&manifest()], TRIPLE, &defined).is_err());
    }

    #[test]
    fn an_elf_island_names_its_exports_without_an_underscore() {
        let defined: BTreeSet<String> = std::iter::once("rydshift:lib:codec:island:4".to_owned())
            .chain(entry_exports("lib:codec"))
            .collect();
        assert_eq!(
            check(&[&manifest()], "x86_64-unknown-linux-gnu", &defined),
            Ok(())
        );
        let underscored = symbols("lib:codec", &["rydshift:lib:codec:island:4"]);
        assert!(check(&[&manifest()], "x86_64-unknown-linux-gnu", &underscored).is_err());
    }

    #[test]
    fn an_island_of_no_machine_hosted_is_refused() {
        let defined = symbols("lib:codec", &["rydshift:lib:codec:island:4"]);
        assert!(check(&[&manifest()], "wasm32-wasip1", &defined).is_err());
    }

    #[test]
    fn an_island_without_what_its_exports_stand_on_is_refused() {
        let mut defined = symbols("lib:codec", &["rydshift:lib:codec:island:4"]);
        defined.remove("_rydshift:lib:codec:message");
        assert!(
            check(&[&manifest()], TRIPLE, &defined).is_err_and(
                |message| message.contains("has no export `rydshift:lib:codec:message`")
            )
        );
    }

    #[test]
    fn a_binary_s_island_holds_its_library_s_island_functions_too() {
        let binary = Manifest {
            crate_name: "tool".to_owned(),
            identity: "tool".to_owned(),
            unit: Unit::Binary,
            exports: vec!["rydshift:bin:tool:island:2".to_owned()],
            ..manifest()
        };
        let mut defined = symbols("lib:codec", &["rydshift:lib:codec:island:4"]);
        defined.extend(symbols("bin:tool", &["rydshift:bin:tool:island:2"]));
        assert_eq!(check(&[&manifest(), &binary], TRIPLE, &defined), Ok(()));
        defined.remove("_rydshift:lib:codec:island:4");
        assert_eq!(
            check(&[&manifest(), &binary], TRIPLE, &defined),
            Err("rydshift: the island of `tool` has no export `rydshift:lib:codec:island:4`: what it reaches is not compiled for aarch64-apple-darwin".to_owned())
        );
    }
}
