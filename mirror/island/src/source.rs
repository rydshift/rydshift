//! The source of each module, as the compiler writes it into a crate an island is compiled from.

/// What the exports stand on.
pub const SUPPORT: &str = include_str!("support.rs");

/// The island's half of the byte codec, a module tree: each file by its path in the tree.
pub const WIRE: [(&str, &str); 4] = [
    ("mod.rs", include_str!("wire/mod.rs")),
    ("format.rs", include_str!("wire/format.rs")),
    ("handle.rs", include_str!("wire/handle.rs")),
    ("lend.rs", include_str!("wire/lend.rs")),
];
