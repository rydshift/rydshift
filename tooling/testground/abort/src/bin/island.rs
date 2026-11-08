//! Covers: fixtures_abort::bin::abort_island.
//! A panic in an island function, where the profile aborts on one: the island is compiled to
//! abort too, so the program ends where the island panicked, with nothing of either side dropped.

/// Says when it is dropped.
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

/// Set aside for the island by its layout query.
fn checked(value: u32) -> u32 {
    let _ = std::mem::size_of::<u32>();
    let _held = Guard("the island's guard");
    assert!(value < 10, "the value {value} is too large");
    value
}

fn main() {
    let _guard = Guard("the program's guard");
    println!("checked: {}", checked(3));
    print!("waiting on the line ");
    checked(42);
    println!("never printed");
}
