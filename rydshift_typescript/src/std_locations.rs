//! Where the program's build read the standard library's source, which places each of the
//! library's own panics (`docs/panic-locations.md`): a module of the crate's own, which every
//! module of the crate imports first, as any of them may be the first one loaded.

use std::fmt::Write;

use rydshift_ir::backend::OutputFile;
use rydshift_ir::{Crate, StdSource};

use super::decisions::TsProgram;
use super::locations::LocationMember;
use super::paths::{relative_specifier, std_locations_file, styled_address, tabled_layouts_file};
use super::runtime::{RUNTIME_MODULE, RuntimeValue};

/// Whether the crate places the library's panics: a dependency does not, as the program's crate
/// places the ones it runs with.
pub(super) fn has_std_locations(krate: &Crate) -> bool {
    krate.std_source.is_some()
}

/// The module that sets where the library's source is, where the crate places the library's
/// panics: a program's crate places them, and a package's for a program that does not.
pub(super) fn std_locations_module(
    krate: &Crate,
    program: &TsProgram,
    tabled_layouts: bool,
) -> Result<Option<OutputFile>, String> {
    let Some(source) = &krate.std_source else {
        return Ok(None);
    };
    let namespace = RuntimeValue::Location.as_str();
    let set = match source {
        StdSource::Program(_) => LocationMember::SetStd,
        StdSource::Package(_) => LocationMember::SetStdDefault,
    };
    let source = serde_json::to_string(source.path())
        .map_err(|error| format!("cannot write where the library's source is: {error}"))?;
    let runtime = program.runtime.as_deref().unwrap_or(RUNTIME_MODULE);
    let mut imports = namespace.to_owned();
    let mut code = format!("{namespace}.{set}({source});\n", set = set.as_str(),);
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
    /// Adds the crate's composed identities to the program's table.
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
