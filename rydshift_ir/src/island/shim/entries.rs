//! The support's exports the host reaches under a crate's key: those of every call, those of an
//! error trait object the island keeps, and those of an allocation the program and the island
//! share.

use super::super::manifest::export_name;
use super::{ENTRIES_MODULE, SUPPORT_MODULE};

/// What the host reaches of the support: the name of each function, which is also the name
/// of its export after the crate's key, its parameters and what it gives back.
const ENTRIES: [(&str, &str, &str); 16] = [
    ("outcome", "", "u32"),
    ("message", "", "*const u8"),
    ("message_length", "", "usize"),
    ("location_file", "", "*const u8"),
    ("location_file_length", "", "usize"),
    ("location_line", "", "u32"),
    ("location_column", "", "u32"),
    ("program_panic", "", "u64"),
    ("input", "length: usize", "*mut u8"),
    ("output", "", "*const u8"),
    ("output_length", "", "usize"),
    ("write_out", "", "()"),
    ("flush_out", "", "()"),
    ("name_thread", "", "()"),
    ("end_main_thread", "", "()"),
    ("caller_site", "line: u32, column: u32", "()"),
];

/// What the host reaches of an error trait object the island keeps, through the codec: the
/// name of each export after the crate's key, its parameters, and its body.
const ERROR_ENTRIES: [(&str, &str, &str); 5] = [
    (
        "error_format",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_format(input, output))",
    ),
    (
        "error_source",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_source(input, output))",
    ),
    (
        "error_description",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_description(input, output))",
    ),
    (
        "error_cause",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_cause(input, output))",
    ),
    (
        "error_release",
        "address: usize",
        "crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::error::release(crate::__rydshift_wire::handle::Address(address)) })",
    ),
];

/// What the host reaches of a cell or an allocation it shares with the island, through the codec: the name
/// of each export after the crate's key, its parameters, and its body.
const SHARED_ENTRIES: [(&str, &str, &str); 5] = [
    (
        "cell_act",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::cells::answer_cell(input, output))",
    ),
    (
        "cell_news",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::cells::answer_news(input, output))",
    ),
    (
        "shared_hold",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_hold(input, output))",
    ),
    (
        "shared_counts",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_counts(input, output))",
    ),
    (
        "shared_upgrade",
        "",
        "crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_upgrade(input, output))",
    ),
];

/// The exports of the support of the crate that the island of a program knows as `key`.
pub fn entry_exports(key: &str) -> Vec<String> {
    ENTRIES
        .iter()
        .map(|(name, _, _)| *name)
        .chain(ERROR_ENTRIES.iter().map(|(name, _, _)| *name))
        .chain(SHARED_ENTRIES.iter().map(|(name, _, _)| *name))
        .map(|name| export_name(key, name))
        .collect()
}

/// The support as the host reaches it, under names that are the crate's own. A program's
/// island holds the support of each of its crates that has island functions, and each is
/// reached by its own names.
pub fn entries_module(key: &str) -> String {
    let mut source = format!("mod {ENTRIES_MODULE} {{ ");
    for (name, params, output) in ENTRIES {
        let arguments: Vec<&str> = params
            .split(',')
            .filter_map(|param| param.split(':').next())
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .collect();
        let arguments = arguments.join(", ");
        source.push_str(&format!(
            "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {name}({params}) -> {output} {{ crate::{SUPPORT_MODULE}::{name}({arguments}) }} ",
            export = export_name(key, name),
        ));
    }
    for (name, params, body) in ERROR_ENTRIES.into_iter().chain(SHARED_ENTRIES) {
        source.push_str(&format!(
            "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {name}({params}) {{ {body} }} ",
            export = export_name(key, name),
        ));
    }
    source.push('}');
    source
}
