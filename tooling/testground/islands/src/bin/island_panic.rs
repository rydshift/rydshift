//! Covers: fixtures_islands::bin::island_binary_panic.
//! A binary whose island function panics: the program ends as Rust's does, with the panic's
//! message and its exit status, after what it printed and the destructors it unwound.

/// Says when it is dropped.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped the program's guard");
    }
}

fn checked(value: u32) -> u32 {
    let _ = std::mem::size_of::<u32>();
    assert!(value < 10, "the value {value} is too large");
    value
}

fn main() {
    let _guard = Guard;
    println!("checked: {}", checked(3));
    print!("about to panic ");
    checked(42);
    println!("never printed");
}
