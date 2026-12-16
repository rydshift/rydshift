use link_opaque_fields::Slot;

/// Gives back a `&mut` into the slot's fields, which reach no value of the program's: no island
/// function is made of it, and no caller of it can be set aside in its place to reach the fields
/// in the island.
fn label_of(slot: &mut Slot) -> &mut String {
    &mut slot.label
    //~^ ERROR rydshift: the values of `Slot` stay in the island, and `label_of` cannot be an island function to reach into one: it returns a `&mut std::string::String`
}

fn main() {
    let mut slot = Slot::new("first");
    label_of(&mut slot).push('!');
    println!("{}", slot.label());
}
