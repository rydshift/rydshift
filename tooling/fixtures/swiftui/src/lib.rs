//! SwiftUI's views as Rust makes them, over `rydshift::apple::swiftui`'s bindings. Natively no
//! binding runs: each module's entries run in the Swift the back end generates, and are held to
//! what `expected/` says the Rust does.

pub mod shapes;
pub mod views;
