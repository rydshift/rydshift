//! A dependency's type whose values stay in the program's island.

use fixtures_islands_handle_dependency::IslandValue;

fn moved(value: IslandValue) -> IslandValue {
    println!("moving value");
    value
}

pub fn main() {
    println!("starting");
    let mut first = IslandValue::new("first");
    println!("made {}", first.label());
    first.rename("renamed");
    let second = moved(first);
    println!("moved {}", second.label());
    drop(second);
    println!("dropped moved value");
    let last = IslandValue::new("last");
    println!("leaving {}", last.label());
}
