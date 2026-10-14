//! Names Rust allows that JavaScript keeps for itself are names like any other.

struct Generator {
    value: u32,
}

fn console(value: u32) -> u32 {
    value + 1
}

fn require(name: &str) -> usize {
    name.len()
}

pub fn main() {
    let eval = 2;
    let arguments = 3;
    let undefined = 5;
    let window = Generator {
        value: eval + arguments,
    };
    let process = console(undefined);
    let module = require("module");
    let exports = window.value * 2;
    println!(
        "{eval} {arguments} {undefined} {} {process} {module} {exports}",
        window.value
    );
}
