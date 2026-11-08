//! Covers: fixtures_abort::bin::abort_panic.
//! A panic where the profile aborts on one: it is reported and ends the process where it is, by
//! `SIGABRT`, with no destructor run and the line waiting on standard output lost.

/// Says when it is dropped.
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn checked(value: u32) -> u32 {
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
