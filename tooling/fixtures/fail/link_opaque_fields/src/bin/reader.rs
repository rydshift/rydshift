use std::fmt::Display;

use link_opaque_fields::Slot;

/// Generic, and taken as a value: no island function is made of it, and no caller of it can be
/// set aside in its place to reach the fields in the island.
fn labelled<T: Display>(slot: &Slot, suffix: T) -> String {
    format!("{}{suffix}", slot.label)
    //~^ ERROR rydshift: the values of `Slot` stay in the island, and `labelled` cannot be an island function to reach into one: it is generic
}

fn main() {
    let slot = Slot::new("first");
    let label: fn(&Slot, u8) -> String = labelled;
    println!("{}", label(&slot, 1));
}
