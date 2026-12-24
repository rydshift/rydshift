//! The C module a crate's generated Swift calls its island through: a module map and a header
//! that declares each export the crate's code calls under a C name, bound to the export's
//! symbol. It declares only: the symbols are the program's island's, which the program links,
//! with the libraries of the system the module map links wherever the module is imported.

use rydshift_ir::adt::{Opaque, Pointer, Representation};
use rydshift_ir::backend::OutputFile;
use rydshift_ir::island::home::{
    Convention, DirectParam, IslandExport, IslandHome, Reached, Scalar,
};
use rydshift_ir::island::manifest::{Unit, crate_key, export_name};
use rydshift_ir::item::{Code, Function, Item};
use rydshift_ir::types::{FloatType, IntType, Type};
use rydshift_ir::{Crate, CrateKind};

use super::native::Native;
use crate::paths::{ISLAND_MODULE_MAP, island_header_directory, island_module};

/// The header of the C module, beside its module map.
const HEADER: &str = "island.h";

/// The support entries of each crate key, each with the C type it gives and its parameters, as
/// the island's support exports them (`rydshift_ir`'s `shim.rs`). What the support gives may be
/// null, which the runtime reads as a failure.
const ENTRIES: [(&str, &str, &str); 26] = [
    ("outcome", "uint32_t", "void"),
    ("message", "const uint8_t *_Nullable", "void"),
    ("message_length", "uintptr_t", "void"),
    ("location_file", "const uint8_t *_Nullable", "void"),
    ("location_file_length", "uintptr_t", "void"),
    ("location_line", "uint32_t", "void"),
    ("location_column", "uint32_t", "void"),
    ("program_panic", "uint64_t", "void"),
    ("input", "uint8_t *_Nullable", "uintptr_t length"),
    ("output", "const uint8_t *_Nullable", "void"),
    ("output_length", "uintptr_t", "void"),
    ("write_out", "void", "void"),
    ("flush_out", "void", "void"),
    ("name_thread", "void", "void"),
    // Unused here: a native island's main thread is the process's, whose values drop at exit.
    ("end_main_thread", "void", "void"),
    // Where the program called a `#[track_caller]` function, its file's name written as input.
    ("caller_site", "void", "uint32_t line, uint32_t column"),
    // An error trait object the island keeps: formatted, its source, description and cause found
    // by bytes, and let go.
    ("error_format", "void", "void"),
    ("error_source", "void", "void"),
    ("error_description", "void", "void"),
    ("error_cause", "void", "void"),
    ("error_release", "void", "uintptr_t address"),
    // A cell whose value is in the island, reached by number, and what went home.
    ("cell_act", "void", "void"),
    ("cell_news", "void", "void"),
    // The counts of an allocation the island shares with the program, by bytes.
    ("shared_hold", "void", "void"),
    ("shared_counts", "void", "void"),
    ("shared_upgrade", "void", "void"),
];

/// The C name of `export`: an export's name has colons, so it is no C identifier.
pub(crate) fn c_function(export: &str) -> String {
    export
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}

/// The symbol `export` is defined as in the island compiled for `native`.
pub(crate) fn symbol(native: Native, export: &str) -> String {
    format!("{}{export}", native.symbol_prefix())
}

/// The key the program's island knows the crate by, which names the support entries its
/// generated code calls.
pub(crate) fn island_key(krate: &Crate) -> String {
    let unit = match krate.kind {
        CrateKind::Library => Unit::Library,
        CrateKind::Binary { .. } => Unit::Binary,
    };
    crate_key(unit, &krate.origin.identity(&krate.name))
}

/// The files of the crate's C module, where its generated code calls into an island. A
/// declaration nothing calls links nothing, so every export of the crate is declared, whichever
/// of its items are generated.
pub(crate) fn header_files(krate: &Crate) -> Result<Vec<OutputFile>, String> {
    match &krate.island {
        IslandHome::None => return Ok(Vec::new()),
        IslandHome::Own | IslandHome::Program(_) => {}
    }
    let mut declarations = Vec::new();
    for item in krate.modules.iter().flat_map(|module| &module.items) {
        match item {
            Item::Function(function) => declare(function, &mut declarations)?,
            Item::Impl(implementation) => {
                for function in &implementation.functions {
                    declare(function, &mut declarations)?;
                }
            }
            Item::Trait(trait_item) => {
                for function in trait_item
                    .methods
                    .iter()
                    .filter_map(|method| method.default.as_ref())
                {
                    declare(function, &mut declarations)?;
                }
            }
            Item::Adt(adt) => {
                if let Representation::Opaque(Opaque {
                    drop,
                    copy,
                    pointer,
                    ..
                }) = &adt.representation
                {
                    // The drop of a value only a pointer knows the size of takes its metadata.
                    let params = match pointer {
                        Pointer::Thin => "uintptr_t address",
                        Pointer::Wide => "uintptr_t address, uintptr_t extent",
                    };
                    if let Some(export) = drop {
                        declarations.push(declaration("void", export, params));
                    }
                    if let Some(export) = copy {
                        declarations.push(declaration("uintptr_t", export, "uintptr_t address"));
                    }
                }
            }
            Item::TypeAlias(_) | Item::Constant(_) => {}
        }
    }
    if declarations.is_empty() {
        return Ok(Vec::new());
    }
    // The island is compiled for the machine the program is built on, where this runs.
    let native = Native::host()?;
    let key = island_key(krate);
    let entries = ENTRIES
        .iter()
        .map(|(name, output, params)| declaration(output, &export_name(&key, name), params));
    let mut header = format!(
        "// What the generated Swift of `{key}` calls of the program's island, each export under a C name.\n#pragma once\n\n#include <stdbool.h>\n#include <stdint.h>\n\n"
    );
    for declared in entries.chain(declarations) {
        header.push_str(&declared.spelled(native));
        header.push('\n');
    }
    let links: String = native
        .libraries()
        .iter()
        .map(|library| format!("    link \"{library}\"\n"))
        .collect();
    let directory = island_header_directory(krate);
    Ok(vec![
        OutputFile {
            path: directory.join(ISLAND_MODULE_MAP),
            code: format!(
                "module {} {{\n    header \"{HEADER}\"\n{links}    export *\n}}\n",
                island_module(krate)?
            ),
        },
        OutputFile {
            path: directory.join(HEADER),
            code: header,
        },
    ])
}

/// Declares `function` when it is reached through an export.
fn declare(function: &Function, declarations: &mut Vec<Declaration>) -> Result<(), String> {
    let Code::Island(island) = &function.code else {
        return Ok(());
    };
    match &island.reached {
        Reached::Whole(export) => declarations.push(island_declaration(
            export,
            island.params.iter().map(|param| &param.ty),
            &function.output,
        )?),
        // What proxies stand in for crosses in bytes.
        Reached::Proxies { export, .. } => {
            declarations.push(declaration("void", &export.name, "void"));
        }
        Reached::Instances(instances) => {
            for instance in &instances.each {
                declarations.push(island_declaration(
                    &instance.export,
                    instance.params.iter(),
                    &instance.output,
                )?);
            }
        }
    }
    Ok(())
}

/// The declaration of `export`, which takes `params` and gives `output`. One whose values cross as
/// bytes takes and gives nothing: they cross through the support's buffers.
fn island_declaration<'ty>(
    export: &IslandExport,
    params: impl Iterator<Item = &'ty Type>,
    output: &Type,
) -> Result<Declaration, String> {
    match export.convention {
        Convention::Bytes => Ok(declaration("void", &export.name, "void")),
        Convention::Direct => {
            let params = params
                .enumerate()
                .map(|(index, ty)| direct_param(index, ty))
                .collect::<Result<Vec<String>, String>>()?;
            let given = match output {
                Type::Unit => "void",
                given => direct_type(given)?,
            };
            let params = if params.is_empty() {
                "void".to_owned()
            } else {
                params.join(", ")
            };
            Ok(declaration(given, &export.name, &params))
        }
    }
}

/// The C parameters of the parameter at `index` of a direct export, of type `ty`: a slice is
/// where its elements start, which a host may leave null for none, and how many there are.
fn direct_param(index: usize, ty: &Type) -> Result<String, String> {
    let slice = |constant: &str, element: &str| {
        format!(
            "{constant}{element} *_Nullable argument{index}_start, uintptr_t argument{index}_length"
        )
    };
    match DirectParam::of(ty) {
        Some(DirectParam::Scalar(scalar)) => Ok(format!("{} argument{index}", c_type(scalar)?)),
        Some(DirectParam::Slice(scalar)) => Ok(slice("const ", c_type(scalar)?)),
        Some(DirectParam::SliceMut(scalar)) => Ok(slice("", c_type(scalar)?)),
        Some(DirectParam::Text) => Ok(slice("const ", "uint8_t")),
        None => Err(not_direct()),
    }
}

/// A C function that gives `output`, of `params`, bound to the symbol of `export`.
struct Declaration {
    output: String,
    export: String,
    params: String,
}

impl Declaration {
    /// It in C, bound to the symbol the island compiled for `native` defines.
    fn spelled(&self, native: Native) -> String {
        format!(
            "{} {}({}) __asm__(\"{}\");",
            self.output,
            c_function(&self.export),
            self.params,
            symbol(native, &self.export)
        )
    }
}

/// A C function bound to the symbol of `export`.
fn declaration(output: &str, export: &str, params: &str) -> Declaration {
    Declaration {
        output: output.to_owned(),
        export: export.to_owned(),
        params: params.to_owned(),
    }
}

/// The error of a value selected to cross as itself that cannot.
fn not_direct() -> String {
    "rydshift: a value that is not one value of the machine was selected to cross to an island as one"
        .to_owned()
}

/// The C type a value of `ty` crosses as when it is one value of the machine, which Swift
/// imports as the type the back end gives `ty`.
fn direct_type(ty: &Type) -> Result<&'static str, String> {
    c_type(Scalar::of(ty).ok_or_else(not_direct)?)
}

/// The C type of a value of the machine, or of each element of a slice of them: a `char` is its
/// scalar value, as Rust holds it.
fn c_type(scalar: Scalar) -> Result<&'static str, String> {
    Ok(match scalar {
        Scalar::Bool => "bool",
        Scalar::Char => "uint32_t",
        Scalar::Int(IntType::I8) => "int8_t",
        Scalar::Int(IntType::I16) => "int16_t",
        Scalar::Int(IntType::I32) => "int32_t",
        Scalar::Int(IntType::I64) => "int64_t",
        Scalar::Int(IntType::Isize) => "intptr_t",
        Scalar::Int(IntType::U8) => "uint8_t",
        Scalar::Int(IntType::U16) => "uint16_t",
        Scalar::Int(IntType::U32) => "uint32_t",
        Scalar::Int(IntType::U64) => "uint64_t",
        Scalar::Int(IntType::Usize) => "uintptr_t",
        Scalar::Float(FloatType::F32) => "float",
        Scalar::Float(FloatType::F64) => "double",
        Scalar::Int(IntType::I128 | IntType::U128) => {
            return Err(
                "rydshift: a 128-bit integer was selected to cross to an island as one value of the machine"
                    .to_owned(),
            );
        }
    })
}

#[cfg(test)]
mod tests {
    use rydshift_ir::island::home::{Convention, IslandExport, LentText, ReadOrder};
    use rydshift_ir::island::shim::entry_exports;
    use rydshift_ir::types::{IntType, Ty, Type};

    use super::{ENTRIES, Native, c_function, export_name, island_declaration};

    #[test]
    fn an_export_is_named_in_c_by_its_letters_and_digits() {
        assert_eq!(
            c_function("rydshift:lib:fixtures_islands:island:3"),
            "rydshift_lib_fixtures_islands_island_3"
        );
    }

    #[test]
    fn the_entries_declared_are_those_the_support_exports() {
        let declared: Vec<String> = ENTRIES
            .iter()
            .map(|(name, _, _)| export_name("lib:codec", name))
            .collect();
        assert_eq!(declared, entry_exports("lib:codec"));
    }

    fn direct(name: &str) -> IslandExport {
        IslandExport {
            name: name.to_owned(),
            convention: Convention::Direct,
            order: ReadOrder::default(),
            goes_home: Vec::new(),
            lent_text: LentText::Copied,
            lent_values: Default::default(),
            lent_layouts: Vec::new(),
        }
    }

    #[test]
    fn a_direct_export_takes_and_gives_its_values_as_c_types() {
        let export = direct("rydshift:lib:c:island:3");
        let count = [Type::Int(IntType::I32)];
        assert_eq!(
            island_declaration(&export, count.iter(), &Type::Int(IntType::Usize)).map(|declared| declared.spelled(Native::MacArm)),
            Ok(
                "uintptr_t rydshift_lib_c_island_3(int32_t argument0) __asm__(\"_rydshift:lib:c:island:3\");"
                    .to_owned()
            )
        );
        assert_eq!(
            island_declaration(&export, [].iter(), &Type::Unit)
                .map(|declared| declared.spelled(Native::MacArm)),
            Ok(
                "void rydshift_lib_c_island_3(void) __asm__(\"_rydshift:lib:c:island:3\");"
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_slice_is_where_its_elements_start_and_how_many_there_are() {
        let export = direct("rydshift:lib:c:island:4");
        let params = [
            Type::Reference {
                mutable: false,
                pointee: Ty::new(Type::Slice(Ty::new(Type::Int(IntType::U8)))),
            },
            Type::Reference {
                mutable: true,
                pointee: Ty::new(Type::Slice(Ty::new(Type::Char))),
            },
            Type::Reference {
                mutable: false,
                pointee: Ty::new(Type::Str),
            },
        ];
        assert_eq!(
            island_declaration(&export, params.iter(), &Type::Bool).map(|declared| declared.spelled(Native::MacArm)),
            Ok(
                "bool rydshift_lib_c_island_4(const uint8_t *_Nullable argument0_start, uintptr_t argument0_length, uint32_t *_Nullable argument1_start, uintptr_t argument1_length, const uint8_t *_Nullable argument2_start, uintptr_t argument2_length) __asm__(\"_rydshift:lib:c:island:4\");"
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_bytes_export_takes_and_gives_nothing() {
        let export = IslandExport {
            name: "rydshift:bin:tool:island:0".to_owned(),
            convention: Convention::Bytes,
            order: ReadOrder::default(),
            goes_home: Vec::new(),
            lent_text: LentText::Copied,
            lent_values: Default::default(),
            lent_layouts: Vec::new(),
        };
        let text = [Type::Str];
        assert_eq!(
            island_declaration(&export, text.iter(), &Type::Str)
                .map(|declared| declared.spelled(Native::MacArm)),
            Ok(
                "void rydshift_bin_tool_island_0(void) __asm__(\"_rydshift:bin:tool:island:0\");"
                    .to_owned()
            )
        );
        assert_eq!(
            island_declaration(&export, text.iter(), &Type::Str)
                .map(|declared| declared.spelled(Native::LinuxX86)),
            Ok(
                "void rydshift_bin_tool_island_0(void) __asm__(\"rydshift:bin:tool:island:0\");"
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_wide_integer_never_crosses_as_one_value() {
        let export = direct("rydshift:lib:c:island:1");
        assert!(island_declaration(&export, [].iter(), &Type::Int(IntType::U128)).is_err());
    }
}
