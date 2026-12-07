//! An island function as generated Swift has it: a call through the C ABI into the program's
//! island, which rustc compiles for the machine the program is built on and the program links.

mod archive;
pub(crate) mod binding;
pub(crate) mod check;
mod entries;
pub(crate) mod header;
pub(crate) mod native;
pub(crate) mod wire;
