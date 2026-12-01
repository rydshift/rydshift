//! The names of the glue of what a bound gives.

use rydshift_ir::types::StdAssociatedType;

/// What names the `occurrence`th of what a bound gives as one associated type, as one whose
/// supertraits are `Index<u8>` and `Index<bool>` gives two of `Output`.
pub(super) fn occurrence_suffix(occurrence: usize) -> String {
    match occurrence {
        0 => String::new(),
        later => format!("_{later}"),
    }
}

/// The name of the metatype parameter that drops the `occurrence`th of what the bound of index
/// `index` gives as `associated`.
pub(crate) fn projected_drop_parameter(
    index: usize,
    associated: StdAssociatedType,
    occurrence: usize,
) -> String {
    format!(
        "drop{}{index}{}",
        associated.as_str(),
        occurrence_suffix(occurrence)
    )
}

/// The name of the glue type that drops the `occurrence`th of what the bound of `index` gives as
/// `associated`.
pub(super) fn projected_glue_name(
    index: usize,
    associated: StdAssociatedType,
    occurrence: usize,
) -> String {
    format!(
        "Drop{}{index}{}",
        associated.as_str(),
        occurrence_suffix(occurrence)
    )
}
