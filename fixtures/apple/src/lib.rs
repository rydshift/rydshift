//! Apple's bindings, as `rydshift::apple` generates them over what Foundation does on every
//! platform. Natively no binding runs: each module's entries run in the Swift the back end
//! generates, and are held to what `expected/` says the Rust does.

pub mod available;
mod bound;
pub mod callback_borrows;
pub mod callbacks;
pub mod cases;
pub mod chars;
pub mod classes;
pub mod conversion_witnesses;
pub mod counts;
pub mod data;
pub mod errors;
pub mod formatters;
pub mod function_values;
pub mod host_protocols;
pub mod notifications;
pub mod platforms;
pub mod proofs;
pub mod protocol_defaults;
pub mod scoped;
pub mod spawned;
pub mod statics;
pub mod tasks;
pub mod text;
pub mod timers;
pub mod tuples;
pub mod undo;
pub mod urls;
pub mod values;
pub mod wide_values;
