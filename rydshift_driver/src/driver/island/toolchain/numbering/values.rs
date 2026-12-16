//! The values an island gives the names it numbers, as C and Rust write them.

use rydshift_ir::island::numbering::{Family, LibcName};

/// The value the island gives each name, in `LibcName::ALL`'s order.
pub(in crate::driver::island) type IslandValues = [(LibcName, i64)];

/// The value `island` gives `name`; every name has one.
pub(super) fn island_value(island: &IslandValues, name: LibcName) -> i64 {
    island
        .iter()
        .find(|(held, _)| *held == name)
        .map_or(name.wasi(), |(_, value)| *value)
}

/// `value` as a literal of `family`: a flag in hexadecimal, any other in decimal.
pub(super) fn literal(family: Family, value: i64) -> String {
    match (family.is_bits(), value < 0) {
        (true, false) => format!("{value:#x}"),
        (true, true) | (false, _) => value.to_string(),
    }
}

/// `value` as a C expression of `family`, a negative one parenthesized.
pub(super) fn c_literal(family: Family, value: i64) -> String {
    if value < 0 {
        format!("({})", literal(family, value))
    } else {
        literal(family, value)
    }
}
