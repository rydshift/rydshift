//! Covers: fixtures_islands::island_environment.
//! An island's arguments and environment are the program's, in the program's order.

use crate::aside::set_aside;

/// The arguments and variables the island reads, and the variable named `name`.
fn environment(name: &str) -> (Vec<String>, Vec<(String, String)>, Option<String>) {
    set_aside!();
    (
        std::env::args().collect(),
        std::env::vars().collect(),
        std::env::var(name).ok(),
    )
}

pub fn main() {
    let (arguments, variables, path) = environment("PATH");
    println!(
        "same arguments: {}",
        arguments == std::env::args().collect::<Vec<_>>()
    );
    println!(
        "as many arguments: {}",
        arguments.len() == std::env::args().count()
    );
    println!(
        "same variables: {}",
        variables == std::env::vars().collect::<Vec<_>>()
    );
    println!("same PATH: {}", path == std::env::var("PATH").ok());
}
