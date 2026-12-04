//! The source of each module, as the compiler writes it into a crate an island is compiled from.

/// What the exports stand on.
pub const SUPPORT: &str = include_str!("support.rs");

/// The atomics of 128 bits an island compiled for WebAssembly declares, a module of the support
/// written for that family alone.
pub const WIDE_ATOMICS: &str = include_str!("wide_atomics.rs");

/// The features of the standard library the support and the codec take, which every crate an
/// island is compiled from turns on: the same as this crate's own.
pub const FEATURES: [&str; 7] = [
    "formatting_options",
    "io_const_error",
    "io_error_more",
    "io_error_inprogress",
    "io_error_too_many_open_files",
    "io_error_input_output_error",
    "io_error_uncategorized",
];

/// The island's half of the byte codec, a module tree: each file by its path in the tree.
pub const WIRE: [(&str, &str); 15] = [
    ("mod.rs", include_str!("wire/mod.rs")),
    ("boxed.rs", include_str!("wire/boxed.rs")),
    ("composed.rs", include_str!("wire/composed.rs")),
    ("error.rs", include_str!("wire/error.rs")),
    ("forget.rs", include_str!("wire/forget.rs")),
    ("format.rs", include_str!("wire/format.rs")),
    ("give.rs", include_str!("wire/give.rs")),
    ("handle.rs", include_str!("wire/handle.rs")),
    ("interned.rs", include_str!("wire/interned.rs")),
    ("io.rs", include_str!("wire/io.rs")),
    ("lend.rs", include_str!("wire/lend.rs")),
    ("messages.rs", include_str!("wire/messages.rs")),
    ("ordered.rs", include_str!("wire/ordered.rs")),
    ("paths.rs", include_str!("wire/paths.rs")),
    ("payload.rs", include_str!("wire/payload.rs")),
];
