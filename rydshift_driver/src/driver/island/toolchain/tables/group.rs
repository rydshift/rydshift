//! The group hashbrown reads a table's control bytes in, in an island's standard library: the
//! group of the target the program was compiled for, not the island's own, as a map's order and
//! its capacity after a reservation follow it.

use std::path::Path;

use rydshift_ir::TableGroup;

use super::super::host_errors::{read, replaced, under, write};

/// The cfg an island's standard library is compiled with that names its group.
pub(in super::super) const GROUP_CFG: &str = "rydshift_table_group";

/// The group exact matching reads, as SSE2, LSX and NEON match.
const EXACT: &str = include_str!("exact.rs.txt");

/// Where hashbrown chooses its group, from `cfg_if! {` up to the line after it.
const CHOSEN: (&str, &str) = ("cfg_if! {", "pub(crate) use self::imp::Group;");

/// What chooses the group instead: the cfg the island is compiled with.
const CHOOSING: &str = "cfg_if! {
    if #[cfg(any(rydshift_table_group = \"wide\", rydshift_table_group = \"neon\"))] {
        mod exact;
        use exact as imp;
    } else {
        mod generic;
        use generic as imp;
    }
}
pub(crate) use self::imp::Group;";

/// The generic group's word, a 64-bit one but where the cfg names the narrow group.
const WORD: (&str, &str) = (
    "    if #[cfg(any(
        target_pointer_width = \"64\",
        target_arch = \"aarch64\",
        target_arch = \"x86_64\",
        target_arch = \"wasm32\",
    ))] {",
    "    if #[cfg(not(rydshift_table_group = \"generic_narrow\"))] {",
);

/// What this module changes, which the toolchain's sources are kept by.
pub(super) const PATCHED: (&str, (&str, &str), &str, (&str, &str)) =
    (EXACT, CHOSEN, CHOOSING, WORD);

/// The value of [`GROUP_CFG`] that names `group`.
pub(in super::super) fn group_cfg(group: TableGroup) -> &'static str {
    match group {
        TableGroup::Wide => "wide",
        TableGroup::Neon => "neon",
        TableGroup::Generic => "generic",
        TableGroup::GenericNarrow => "generic_narrow",
    }
}

/// The group hashbrown chooses on the host, which the driver is compiled for, as its `cfg_if!`
/// chooses it.
pub(in super::super) fn host_group() -> TableGroup {
    if cfg!(all(
        target_feature = "sse2",
        any(target_arch = "x86", target_arch = "x86_64")
    )) {
        TableGroup::Wide
    } else if cfg!(all(
        target_arch = "aarch64",
        target_feature = "neon",
        target_endian = "little"
    )) {
        TableGroup::Neon
    } else if cfg!(all(target_arch = "loongarch64", target_feature = "lsx")) {
        TableGroup::Wide
    } else if cfg!(any(
        target_pointer_width = "64",
        target_arch = "aarch64",
        target_arch = "x86_64",
        target_arch = "wasm32",
    )) {
        TableGroup::Generic
    } else {
        TableGroup::GenericNarrow
    }
}

/// Makes the hashbrown at `hashbrown` choose its group by [`GROUP_CFG`].
pub(super) fn grouped(hashbrown: &Path) -> Result<(), String> {
    let group = under(hashbrown, &["src", "control", "group"]);
    let chooser = group.join("mod.rs");
    write(
        &chooser,
        &between_replaced(&read(&chooser)?, CHOSEN, CHOOSING)?,
    )?;
    write(&group.join("exact.rs"), EXACT)?;
    let generic = group.join("generic.rs");
    write(&generic, &replaced(&read(&generic)?, WORD)?)
}

/// Replaces what `source` holds from `start` through `end`, each of which it holds once.
fn between_replaced(source: &str, (start, end): (&str, &str), to: &str) -> Result<String, String> {
    let once = |from: &str| match source.match_indices(from).collect::<Vec<_>>()[..] {
        [(at, _)] => Ok(at),
        ref found => {
            let count = found.len();
            Err(format!(
                "rydshift: the island's standard library holds {count} of the text it is changed at, where it changes one: {from}"
            ))
        }
    };
    let from = once(start)?;
    let through = once(end)?.saturating_add(end.len());
    match (source.get(..from), source.get(through..)) {
        (Some(before), Some(after)) if from <= through => Ok(format!("{before}{to}{after}")),
        _ => Err(format!(
            "rydshift: the island's standard library holds `{end}` before `{start}`, where it changes what lies between"
        )),
    }
}
