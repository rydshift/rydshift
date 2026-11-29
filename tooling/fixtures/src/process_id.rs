//! The current process identity, called directly and through a standard function value.

pub fn main() {
    let direct = std::process::id();
    let id = std::process::id;
    let indirect = id();
    println!("{} {} {}", direct != 0, indirect != 0, direct == indirect);
}
