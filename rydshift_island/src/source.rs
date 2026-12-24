//! The source of each module, as the compiler writes it into a crate an island is compiled from.

use std::format;
use std::string::String;
use std::vec::Vec;

/// What the exports stand on.
pub const SUPPORT: &str = include_str!("support.rs");

/// The atomics of 128 bits an island compiled for WebAssembly declares, a module of the support
/// written for that family alone.
pub const WIDE_ATOMICS: &str = include_str!("wide_atomics.rs");

/// The features of the standard library the support and the codec take, which every crate an
/// island is compiled from turns on: the same as this crate's own.
pub const FEATURES: [&str; 11] = [
    "formatting_options",
    "ptr_metadata",
    "binary_heap_from_raw_vec",
    "io_const_error",
    "io_error_more",
    "io_error_inprogress",
    "io_error_too_many_open_files",
    "io_error_input_output_error",
    "io_error_uncategorized",
    "mutex_data_ptr",
    "rwlock_data_ptr",
];

/// The attribute that turns on the atomics of 128 bits, which only a target that has them knows.
pub const WIDE_ATOMICS_FEATURE: &str =
    "cfg_attr(target_has_atomic = \"128\", feature(integer_atomics))";

/// The file of the codec's tuples, at whose end the compiler writes `tuple_codec` of each longer
/// tuple the crate's values hold.
pub const TUPLES: &str = "tuples.rs";

/// How many fields the longest tuple has whose codec [`WIRE`] holds.
pub const LONGEST_TUPLE: usize = 8;

/// The codec of a tuple of `length` fields.
pub fn tuple_codec(length: usize) -> String {
    let fields: Vec<String> = (0..length)
        .map(|index| format!("Field{index} field{index} {index}"))
        .collect();
    format!("\ntuples! {{ ({}) }}\n", fields.join(", "))
}

/// The island's half of the byte codec, a module tree: each file by its path in the tree.
pub const WIRE: [(&str, &str); 76] = [
    ("mod.rs", include_str!("wire/mod.rs")),
    ("addresses.rs", include_str!("wire/addresses.rs")),
    ("allocations.rs", include_str!("wire/allocations.rs")),
    ("boxed.rs", include_str!("wire/boxed.rs")),
    ("cells.rs", include_str!("wire/cells.rs")),
    ("cells/acts.rs", include_str!("wire/cells/acts.rs")),
    ("cells/adopted.rs", include_str!("wire/cells/adopted.rs")),
    ("cells/atomics.rs", include_str!("wire/cells/atomics.rs")),
    ("cells/foreign.rs", include_str!("wire/cells/foreign.rs")),
    ("cells/homeward.rs", include_str!("wire/cells/homeward.rs")),
    ("cells/kept.rs", include_str!("wire/cells/kept.rs")),
    ("cells/kinds.rs", include_str!("wire/cells/kinds.rs")),
    ("cells/loans.rs", include_str!("wire/cells/loans.rs")),
    ("cells/locks.rs", include_str!("wire/cells/locks.rs")),
    ("cells/once.rs", include_str!("wire/cells/once.rs")),
    ("cells/referred.rs", include_str!("wire/cells/referred.rs")),
    ("cells/walk.rs", include_str!("wire/cells/walk.rs")),
    ("composed.rs", include_str!("wire/composed.rs")),
    ("duration.rs", include_str!("wire/duration.rs")),
    ("error.rs", include_str!("wire/error.rs")),
    ("error/host.rs", include_str!("wire/error/host.rs")),
    ("exit_code.rs", include_str!("wire/exit_code.rs")),
    ("forget.rs", include_str!("wire/forget.rs")),
    ("format.rs", include_str!("wire/format.rs")),
    ("give.rs", include_str!("wire/give.rs")),
    ("gathered.rs", include_str!("wire/gathered.rs")),
    ("handle.rs", include_str!("wire/handle.rs")),
    ("handle/bits.rs", include_str!("wire/handle/bits.rs")),
    ("handle/extent.rs", include_str!("wire/handle/extent.rs")),
    (
        "handle/instances.rs",
        include_str!("wire/handle/instances.rs"),
    ),
    ("hashed.rs", include_str!("wire/hashed.rs")),
    ("held.rs", include_str!("wire/held.rs")),
    ("held/wide.rs", include_str!("wire/held/wide.rs")),
    ("homes.rs", include_str!("wire/homes.rs")),
    ("input.rs", include_str!("wire/input.rs")),
    ("io_slice.rs", include_str!("wire/io_slice.rs")),
    ("lend/adopting.rs", include_str!("wire/lend/adopting.rs")),
    ("lend/homes.rs", include_str!("wire/lend/homes.rs")),
    ("lend/pools.rs", include_str!("wire/lend/pools.rs")),
    ("lend/rows.rs", include_str!("wire/lend/rows.rs")),
    ("lend/runs.rs", include_str!("wire/lend/runs.rs")),
    ("lend/slices.rs", include_str!("wire/lend/slices.rs")),
    ("lend/slots.rs", include_str!("wire/lend/slots.rs")),
    ("lend/text.rs", include_str!("wire/lend/text.rs")),
    ("interned.rs", include_str!("wire/interned.rs")),
    ("io.rs", include_str!("wire/io.rs")),
    ("island_values.rs", include_str!("wire/island_values.rs")),
    (
        "island_values/bound.rs",
        include_str!("wire/island_values/bound.rs"),
    ),
    (
        "island_values/housed.rs",
        include_str!("wire/island_values/housed.rs"),
    ),
    ("kept.rs", include_str!("wire/kept.rs")),
    ("lend.rs", include_str!("wire/lend.rs")),
    ("lent_out.rs", include_str!("wire/lent_out.rs")),
    ("lent_parts.rs", include_str!("wire/lent_parts.rs")),
    ("lent_values.rs", include_str!("wire/lent_values.rs")),
    ("lent_where.rs", include_str!("wire/lent_where.rs")),
    ("located.rs", include_str!("wire/located.rs")),
    ("messages.rs", include_str!("wire/messages.rs")),
    ("objects.rs", include_str!("wire/objects.rs")),
    ("ordered.rs", include_str!("wire/ordered.rs")),
    ("ordering.rs", include_str!("wire/ordering.rs")),
    ("parts.rs", include_str!("wire/parts.rs")),
    ("paths.rs", include_str!("wire/paths.rs")),
    ("payload.rs", include_str!("wire/payload.rs")),
    ("primitive.rs", include_str!("wire/primitive.rs")),
    ("places.rs", include_str!("wire/places.rs")),
    ("proxy.rs", include_str!("wire/proxy.rs")),
    ("sequences.rs", include_str!("wire/sequences.rs")),
    (
        "sequences/deque.rs",
        include_str!("wire/sequences/deque.rs"),
    ),
    ("shared.rs", include_str!("wire/shared.rs")),
    ("shared/aliased.rs", include_str!("wire/shared/aliased.rs")),
    ("shared/foreign.rs", include_str!("wire/shared/foreign.rs")),
    ("shared/link.rs", include_str!("wire/shared/link.rs")),
    (
        "shared/pointers.rs",
        include_str!("wire/shared/pointers.rs"),
    ),
    ("shared/weak.rs", include_str!("wire/shared/weak.rs")),
    (TUPLES, include_str!("wire/tuples.rs")),
    ("wrapped.rs", include_str!("wire/wrapped.rs")),
];
