//! What is checked of a WebAssembly island before it is put beside the generated code: that it
//! exports what the manifests of the crates it holds ask for, takes nothing the runtime does not
//! provide, and unwinds where the program does.

use rydshift_ir::backend::BuiltIsland;
use rydshift_ir::island::manifest::{Manifest, crate_key};
use rydshift_ir::island::shim::entry_exports;
use rydshift_ir::translation::Panics;

use super::wasm::{Declarations, HostImport, declarations};
use crate::runtime::island_imports::host_imports;

/// What is wrong with `island`.
pub(crate) fn check_island(island: &BuiltIsland<'_>) -> Result<(), String> {
    let declared = declarations(island.bytes).map_err(|malformed| {
        format!(
            "rydshift: the island at {} cannot be read: {malformed}",
            island.path.display()
        )
    })?;
    check(
        island.held,
        &island.target.triple,
        &host_imports(),
        &declared,
    )
}

/// What is wrong with the island `declared` describes, compiled for `triple`, when it is not the
/// one that holds the crates of `held`, or takes what is not in `provided`. The last of them is
/// the crate the island is built for.
fn check(
    held: &[&Manifest],
    triple: &str,
    provided: &[HostImport],
    declared: &Declarations,
) -> Result<(), String> {
    let Some(built) = held.last() else {
        return Ok(());
    };
    let name = &built.crate_name;
    for manifest in held {
        let entries = entry_exports(&crate_key(manifest.unit, &manifest.identity));
        let missing = manifest
            .exports
            .iter()
            .chain(&entries)
            .find(|export| !declared.exports.contains(export));
        if let Some(export) = missing {
            return Err(format!(
                "rydshift: the island of `{name}` has no export `{export}`: what it reaches is not compiled for {triple}"
            ));
        }
    }
    // Every import the host lacks is named at once, each where its crate declares it.
    let missing: Vec<String> = declared
        .imports
        .iter()
        .filter(|import| !provided.contains(import))
        .map(|import| {
            let declaration = held
                .iter()
                .flat_map(|manifest| &manifest.foreign)
                .find(|foreign| foreign.module == import.module && foreign.name == import.name)
                .map_or_else(String::new, |foreign| {
                    format!(
                        "\n --> {}:{}:{}",
                        foreign.file.display(),
                        foreign.line,
                        foreign.column
                    )
                });
            format!(
                "rydshift: the island of `{name}` takes `{}` from `{}`, which its host does not provide{declaration}",
                import.name, import.module
            )
        })
        .collect();
    if !missing.is_empty() {
        return Err(missing.join("\n"));
    }
    if built.panics == Panics::Throw && !declared.tags {
        return Err(format!(
            "rydshift: the island of `{name}` aborts where it should unwind: `-C panic=unwind` did not reach its build, which a `rustflags` setting for {triple} in a cargo configuration keeps from it"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rydshift_ir::TableGroup;
    use rydshift_ir::island::manifest::{Manifest, Unit};
    use rydshift_ir::island::shim::entry_exports;
    use rydshift_ir::translation::Panics;

    use super::super::wasm::{Declarations, HostImport};
    use super::check;
    use crate::capabilities::{WASM, wasm_target};

    fn import(name: &str) -> HostImport {
        HostImport {
            module: "host".to_owned(),
            name: name.to_owned(),
        }
    }

    fn provided() -> Vec<HostImport> {
        vec![import("write")]
    }

    fn manifest() -> Manifest {
        Manifest {
            features: Vec::new(),
            crate_name: "codec".to_owned(),
            identity: "codec".to_owned(),
            unit: Unit::Library,
            target: wasm_target(WASM),
            threads: false,
            atomic_width: 64,
            table_group: TableGroup::Wide,
            numbering: rydshift_ir::island::numbering::Numbering::default(),
            overflow_checks: true,
            debug_assertions: true,
            panics: Panics::Throw,
            artifact: PathBuf::from("codec.wasm"),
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

    /// The island the manifest asks for.
    fn island() -> Declarations {
        Declarations {
            imports: vec![import("write")],
            exports: ["_initialize", "rydshift:lib:codec:island:4"]
                .into_iter()
                .map(str::to_owned)
                .chain(entry_exports("lib:codec"))
                .collect(),
            tags: true,
        }
    }

    #[test]
    fn the_island_asked_for_passes() {
        assert_eq!(
            check(&[&manifest()], WASM.triple, &provided(), &island()),
            Ok(())
        );
    }

    #[test]
    fn an_island_function_that_was_not_compiled_is_named() {
        let mut declared = island();
        declared
            .exports
            .retain(|export| export != "rydshift:lib:codec:island:4");
        assert_eq!(
            check(&[&manifest()], WASM.triple, &provided(), &declared),
            Err("rydshift: the island of `codec` has no export `rydshift:lib:codec:island:4`: what it reaches is not compiled for wasm64-wasip1".to_owned())
        );
    }

    #[test]
    fn an_island_without_what_its_exports_stand_on_is_refused() {
        let mut declared = island();
        declared
            .exports
            .retain(|export| export != "rydshift:lib:codec:message");
        assert!(
            check(&[&manifest()], WASM.triple, &provided(), &declared).is_err_and(|message| {
                message.contains("has no export `rydshift:lib:codec:message`")
            })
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
        let mut declared = island();
        declared
            .exports
            .push("rydshift:bin:tool:island:2".to_owned());
        declared.exports.extend(entry_exports("bin:tool"));
        assert_eq!(
            check(&[&manifest(), &binary], WASM.triple, &provided(), &declared),
            Ok(())
        );
        // The binary's island without the library's island functions.
        declared
            .exports
            .retain(|export| export != "rydshift:lib:codec:island:4");
        assert_eq!(
            check(&[&manifest(), &binary], WASM.triple, &provided(), &declared),
            Err("rydshift: the island of `tool` has no export `rydshift:lib:codec:island:4`: what it reaches is not compiled for wasm64-wasip1".to_owned())
        );
    }

    #[test]
    fn what_the_host_does_not_provide_is_named() {
        let mut declared = island();
        declared.imports.push(import("random_get"));
        declared.imports.push(import("path_rename"));
        assert_eq!(
            check(&[&manifest()], WASM.triple, &provided(), &declared),
            Err("rydshift: the island of `codec` takes `random_get` from `host`, which its host does not provide\nrydshift: the island of `codec` takes `path_rename` from `host`, which its host does not provide".to_owned())
        );
    }

    #[test]
    fn an_island_that_cannot_unwind_is_refused() {
        let mut declared = island();
        declared.tags = false;
        assert!(
            check(&[&manifest()], WASM.triple, &provided(), &declared)
                .is_err_and(|message| message.contains("aborts where it should unwind"))
        );
    }

    #[test]
    fn an_island_that_aborts_as_its_program_does_needs_no_unwinding() {
        let mut declared = island();
        declared.tags = false;
        let aborting = Manifest {
            panics: Panics::Abort,
            ..manifest()
        };
        assert_eq!(
            check(&[&aborting], WASM.triple, &provided(), &declared),
            Ok(())
        );
    }
}
