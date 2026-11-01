//! AppKit's bindings, as `rydshift::apple::appkit` generates them, on the Mac. Natively no binding
//! runs: each module's entries run in the Swift the back end generates, and are held to what
//! `expected/` says the Rust does.

pub mod actions;
pub mod delegates;
pub mod workers;
