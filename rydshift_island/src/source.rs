//! The source of each module, as the compiler writes it into a crate an island is compiled from.

/// What the exports stand on.
pub const SUPPORT: &str = include_str!("support.rs");

/// The atomics of 128 bits an island compiled for WebAssembly declares, a module of the support
/// written for that family alone.
pub const WIDE_ATOMICS: &str = include_str!("wide_atomics.rs");

/// The features of the standard library the support and the codec take, which every crate an
/// island is compiled from turns on: the same as this crate's own.
pub const FEATURES: [&str; 8] = [
    "formatting_options",
    "ptr_metadata",
    "io_const_error",
    "io_error_more",
    "io_error_inprogress",
    "io_error_too_many_open_files",
    "io_error_input_output_error",
    "io_error_uncategorized",
];

/// The island's half of the byte codec, a module tree: each file by its path in the tree.
pub const WIRE: [(&str, &str); 30] = [
    ("mod.rs", include_str!("wire/mod.rs")),
    ("addresses.rs", include_str!("wire/addresses.rs")),
    ("boxed.rs", include_str!("wire/boxed.rs")),
    ("composed.rs", include_str!("wire/composed.rs")),
    ("duration.rs", include_str!("wire/duration.rs")),
    ("elements.rs", include_str!("wire/elements.rs")),
    ("error.rs", include_str!("wire/error.rs")),
    ("exit_code.rs", include_str!("wire/exit_code.rs")),
    ("forget.rs", include_str!("wire/forget.rs")),
    ("format.rs", include_str!("wire/format.rs")),
    ("give.rs", include_str!("wire/give.rs")),
    ("handle.rs", include_str!("wire/handle.rs")),
    ("hashed.rs", include_str!("wire/hashed.rs")),
    ("held.rs", include_str!("wire/held.rs")),
    ("interned.rs", include_str!("wire/interned.rs")),
    ("io.rs", include_str!("wire/io.rs")),
    ("island_values.rs", include_str!("wire/island_values.rs")),
    ("kept.rs", include_str!("wire/kept.rs")),
    ("lend.rs", include_str!("wire/lend.rs")),
    ("messages.rs", include_str!("wire/messages.rs")),
    ("ordered.rs", include_str!("wire/ordered.rs")),
    ("ordering.rs", include_str!("wire/ordering.rs")),
    ("parts.rs", include_str!("wire/parts.rs")),
    ("paths.rs", include_str!("wire/paths.rs")),
    ("payload.rs", include_str!("wire/payload.rs")),
    ("primitive.rs", include_str!("wire/primitive.rs")),
    ("proxy.rs", include_str!("wire/proxy.rs")),
    ("shared.rs", include_str!("wire/shared.rs")),
    (
        "shared/pointers.rs",
        include_str!("wire/shared/pointers.rs"),
    ),
    ("taken.rs", include_str!("wire/taken.rs")),
];
