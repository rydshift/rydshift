//! Covers: fixtures_abort::bin::abort_in_library.
//! A panic in what the standard library runs, a closure an iterator calls, ends the process
//! there: neither the closure's guard nor the program's is dropped.

/// Says when it is dropped.
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn main() {
    let _guard = Guard("the program's guard");
    let values = [10_u32, 20, 30];
    let doubled: Vec<u32> = values
        .iter()
        .map(|value| {
            let _held = Guard("a guard of the closure");
            value * 2
        })
        .collect();
    println!("{doubled:?}");
    let picked: Vec<u32> = [1_usize, 2, 3]
        .iter()
        .map(|index| {
            let _held = Guard("a guard of the closure");
            values[*index]
        })
        .collect();
    println!("never printed: {picked:?}");
}
