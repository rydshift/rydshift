//! The crate's table of where the standard library's own panics are reported, as the build's
//! rustc placed them: a module of its own, which every module of the crate imports first, as
//! any of them may be the first one loaded (`docs/panic-locations.md`).

use std::fmt::Write;

use rydshift_ir::Crate;
use rydshift_ir::backend::OutputFile;
use rydshift_ir::std_sites::SiteFamily;

use super::decisions::TsProgram;
use super::locations::LocationMember;
use super::paths::std_locations_file;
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
    Ok(Some(OutputFile {
        path: std_locations_file(krate),
        code: format!(
            "import {{ {namespace} }} from \"{runtime}\";\n\n{namespace}.{set}({{\n{families}}});\n",
            runtime = program.runtime.as_deref().unwrap_or(RUNTIME_MODULE),
            set = LocationMember::SetStd.as_str(),
        ),
    }))
}
