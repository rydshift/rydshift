//! Apple's bindings, written by hand over what Foundation does on every platform. Natively no
//! binding runs: each module's entries run in the Swift the back end generates, and are held to
//! what `expected/` says the Rust does.

pub mod available;
pub mod classes;
pub mod data;
pub mod errors;
pub mod formatters;
mod foundation;
pub mod proofs;
pub mod statics;
pub mod text;
pub mod undo;
pub mod urls;
pub mod values;
