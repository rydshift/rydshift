//! An island function as generated Swift has it: a call through the C ABI into the program's
//! island, which rustc compiles natively and the program links.

mod archive;
pub(crate) mod binding;
pub(crate) mod check;
pub(crate) mod header;
pub(crate) mod wire;
