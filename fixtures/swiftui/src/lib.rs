//! SwiftUI's views as Rust makes them, over bindings of SwiftUI written by hand. Natively no
//! binding runs: each module's entries run in the Swift the back end generates, and are held to
//! what `expected/` says the Rust does.

mod ui;

pub mod views;
