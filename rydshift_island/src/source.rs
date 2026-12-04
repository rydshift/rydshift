//! The source of each module, as the compiler writes it into a crate an island is compiled from.

/// What the exports stand on.
pub const SUPPORT: &str = include_str!("support.rs");

/// The atomics of 128 bits an island compiled for WebAssembly declares, a module of the support
/// written for that family alone.
pub const WIDE_ATOMICS: &str = include_str!("wide_atomics.rs");

/// The island's half of the byte codec, a module tree: each file by its path in the tree.
pub const WIRE: [(&str, &str); 8] = [
    ("mod.rs", include_str!("wire/mod.rs")),
    ("boxed.rs", include_str!("wire/boxed.rs")),
    ("composed.rs", include_str!("wire/composed.rs")),
    ("format.rs", include_str!("wire/format.rs")),
    ("handle.rs", include_str!("wire/handle.rs")),
    ("lend.rs", include_str!("wire/lend.rs")),
    ("ordered.rs", include_str!("wire/ordered.rs")),
    ("paths.rs", include_str!("wire/paths.rs")),
];
