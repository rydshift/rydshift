//! The arguments and environment inside an island, which runs in the program's process: the
//! same arguments in the same order, and the same variables, as the program reads.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// The arguments the island reads.
pub fn island_arguments() -> Vec<String> {
    set_aside!();
    std::env::args().collect()
}

/// The variables the island reads, and the one named `name`.
pub fn island_variables(name: &str) -> (Vec<(String, String)>, Option<String>) {
    set_aside!();
    (std::env::vars().collect(), std::env::var(name).ok())
}

pub fn main() {
    let arguments = island_arguments();
    println!(
        "same arguments: {}",
        arguments == std::env::args().collect::<Vec<_>>()
    );
    println!(
        "as many arguments: {}",
        arguments.len() == std::env::args().count()
    );
    let (variables, path) = island_variables("PATH");
    println!(
        "same variables: {}",
        variables == std::env::vars().collect::<Vec<_>>()
    );
    println!("same PATH: {}", path == std::env::var("PATH").ok());
}
