//! The crate's table of where the standard library's own panics are reported, as the build's
//! rustc placed them: a module of its own, which every module of the crate imports first, as
//! any of them may be the first one loaded (`docs/panic-locations.md`).

use std::fmt::Write;

use rydshift_ir::Crate;
use rydshift_ir::backend::OutputFile;
use rydshift_ir::std_sites::SiteFamily;

use super::decisions::TsProgram;
use super::locations::LocationMember;
use super::paths::{relative_specifier, std_locations_file, styled_address, tabled_layouts_file};
use super::runtime::{RUNTIME_MODULE, RuntimeValue};

/// Whether the crate sets the table: a dependency carries none, as the program's crate sets the
/// one it runs with.
pub(super) fn has_std_locations(krate: &Crate) -> bool {
    !krate.std_locations.is_empty()
}

/// The module that sets the crate's table, where it has one.
pub(super) fn std_locations_module(
    krate: &Crate,
    program: &TsProgram,
    tabled_layouts: bool,
) -> Result<Option<OutputFile>, String> {
    if !has_std_locations(krate) {
        return Ok(None);
    }
    let namespace = RuntimeValue::Location.as_str();
    let at = LocationMember::At.as_str();
    let mut families = String::new();
    for family in SiteFamily::ALL {
        let mut fields = String::new();
        for (site, location) in &krate.std_locations {
            let (held_by, field) = site.member();
            if held_by != *family {
                continue;
            }
            let file = usize::try_from(location.file.0)
                .ok()
                .and_then(|index| krate.source_files.get(index))
                .ok_or_else(|| "rydshift: a panic location names no source file".to_owned())?;
            let file = serde_json::to_string(file)
                .map_err(|error| format!("cannot write a panic location's file: {error}"))?;
            writeln!(
                fields,
                "\t\t{field}: {namespace}.{at}({file}, {}, {}),",
                location.line, location.column
            )
            .map_err(|error| format!("cannot write the table of panic locations: {error}"))?;
        }
        writeln!(families, "\t{}: {{\n{fields}\t}},", family.as_str())
            .map_err(|error| format!("cannot write the table of panic locations: {error}"))?;
    }
    let runtime = program.runtime.as_deref().unwrap_or(RUNTIME_MODULE);
    let mut imports = namespace.to_owned();
    let mut code = format!(
        "{namespace}.{set}({{\n{families}}});\n",
        set = LocationMember::SetStd.as_str(),
    );
    if let Some(identities) = composed_identities(krate)? {
        let type_id = RuntimeValue::TypeId.as_str();
        write!(imports, ", {type_id}")
            .and_then(|()| {
                writeln!(
                    code,
                    "{type_id}.{set}([\n{identities}]);",
                    set = TypeIdMember::SetComposed.as_str(),
                )
            })
            .map_err(|error| format!("cannot write the table of composed identities: {error}"))?;
    }
    // The program's table of layouts is set before anything that reads it runs.
    let tabled = if tabled_layouts {
        let specifier = styled_address(
            relative_specifier(&std_locations_file(krate), &tabled_layouts_file(krate)),
            program.imports,
        );
        format!("import \"{specifier}\";\n")
    } else {
        String::new()
    };
    Ok(Some(OutputFile {
        path: std_locations_file(krate),
        code: format!("{tabled}import {{ {imports} }} from \"{runtime}\";\n\n{code}"),
    }))
}

/// A member of the runtime's `TypeId` namespace the crate's root sets.
#[derive(Clone, Copy)]
enum TypeIdMember {
    /// Sets the program's table of composed identities.
    SetComposed,
}

impl TypeIdMember {
    const fn as_str(self) -> &'static str {
        match self {
            Self::SetComposed => "setComposed",
        }
    }
}

/// The entries of rustc's identity of each instance of a composed type generic code reads the
/// identity of, where the program has any.
fn composed_identities(krate: &Crate) -> Result<Option<String>, String> {
    if krate.composed_identities.is_empty() {
        return Ok(None);
    }
    let mut entries = String::new();
    for entry in &krate.composed_identities {
        let atoms = entry
            .atoms
            .iter()
            .map(|atom| format!("\"{atom}\""))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(
            entries,
            "\t[\"{}\", [{atoms}], \"{}\"],",
            entry.template, entry.identity
        )
        .map_err(|error| format!("cannot write the table of composed identities: {error}"))?;
    }
    Ok(Some(entries))
}
