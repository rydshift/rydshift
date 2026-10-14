//! The Rust an island is compiled with that the crate does not have: an export for each
//! island function, and what the exports stand on.

use super::classification::{Home, Safety};
use crate::ir::island::Island;

/// The module the support source is written into, at the root of the crate.
const SUPPORT_MODULE: &str = "__rydshift_support";
/// The module of a module's exports. It is a child of the module whose functions it
/// exports, so it can name them whatever their visibility.
const EXPORTS_MODULE: &str = "__rydshift_exports";

const SUPPORT_SOURCE: &str = include_str!("../../../mirror/island/src/support.rs");

/// What the exports stand on, as a module of the crate.
pub fn support_module() -> String {
    format!("mod {SUPPORT_MODULE} {{\n{SUPPORT_SOURCE}}}")
}

/// The exports of the island functions of one module. It is one line, so that it can be
/// written before the module's closing brace without moving anything to another line.
pub fn exports_module<'a>(functions: impl IntoIterator<Item = (&'a Island, &'a Home)>) -> String {
    let mut source = format!("mod {EXPORTS_MODULE} {{ ");
    for (island, home) in functions {
        let params: Vec<String> = island
            .signature
            .params
            .iter()
            .enumerate()
            .map(|(index, param)| format!("argument{index}: {}", param.scalar.rust_name()))
            .collect();
        let arguments: Vec<String> = (0..island.signature.params.len())
            .map(|index| format!("argument{index}"))
            .collect();
        let output = island
            .signature
            .output
            .map_or_else(String::new, |scalar| format!(" -> {}", scalar.rust_name()));
        let call = format!("super::{}({})", home.function, arguments.join(", "));
        let call = match home.safety {
            Safety::Safe => call,
            Safety::Unsafe => format!("unsafe {{ {call} }}"),
        };
        source.push_str(&format!(
            "#[unsafe(no_mangle)] pub extern \"C\" fn {export}({params}){output} {{ crate::{SUPPORT_MODULE}::guarded(|| {call}) }} ",
            export = island.export,
            params = params.join(", "),
        ));
    }
    source.push('}');
    source
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{exports_module, support_module};
    use crate::ir::island::{Island, IslandParam, IslandSignature, Scalar};
    use crate::ir::types::{FloatType, IntType};
    use crate::island::classification::{Home, Safety};
    use crate::island::manifest::Position;

    fn home(function: &str, safety: Safety) -> Home {
        Home {
            file: PathBuf::from("lib.rs"),
            position: Position::End,
            function: function.to_owned(),
            safety,
        }
    }

    fn island(export: &str, params: &[Scalar], output: Option<Scalar>) -> Island {
        Island {
            export: export.to_owned(),
            signature: IslandSignature {
                params: params
                    .iter()
                    .map(|scalar| IslandParam {
                        name: "as the program names it".to_owned(),
                        scalar: *scalar,
                    })
                    .collect(),
                output,
            },
        }
    }

    #[test]
    fn an_export_runs_its_function_guarded_and_names_it_through_the_module_above() {
        let mix = island(
            "__rydshift_island_7",
            &[Scalar::Int(IntType::U8), Scalar::Float(FloatType::F64)],
            Some(Scalar::Bool),
        );
        assert_eq!(
            exports_module([(&mix, &home("mix", Safety::Safe))]),
            "mod __rydshift_exports { #[unsafe(no_mangle)] pub extern \"C\" fn __rydshift_island_7(argument0: u8, argument1: f64) -> bool { crate::__rydshift_support::guarded(|| super::mix(argument0, argument1)) } }"
        );
    }

    #[test]
    fn a_function_that_returns_nothing_and_an_unsafe_one() {
        let pulse = island("__rydshift_island_1", &[], None);
        let poke = island("__rydshift_island_2", &[Scalar::Char], None);
        assert_eq!(
            exports_module([
                (&pulse, &home("pulse", Safety::Safe)),
                (&poke, &home("r#match", Safety::Unsafe)),
            ]),
            "mod __rydshift_exports { #[unsafe(no_mangle)] pub extern \"C\" fn __rydshift_island_1() { crate::__rydshift_support::guarded(|| super::pulse()) } #[unsafe(no_mangle)] pub extern \"C\" fn __rydshift_island_2(argument0: char) { crate::__rydshift_support::guarded(|| unsafe { super::r#match(argument0) }) } }"
        );
    }

    #[test]
    fn the_exports_are_one_line() {
        let pulse = island("__rydshift_island_1", &[], None);
        assert!(!exports_module([(&pulse, &home("pulse", Safety::Safe))]).contains('\n'));
    }

    #[test]
    fn the_support_is_the_source_the_exports_name() {
        let support = support_module();
        assert!(support.starts_with("mod __rydshift_support {\n"));
        assert!(support.contains("pub fn guarded<"));
        assert!(support.ends_with('}'));
    }
}
