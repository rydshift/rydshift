use link_opaque_fields::Slot;

fn main() {
    let slot = Slot::new("first");
    println!("{}", slot.label);
    //~^ ERROR rydshift: the values of `link_opaque_fields::Slot` stay in the island of the library that declares it
    let Slot { label, .. } = Slot::new("second");
    //~^ ERROR rydshift: the values of `link_opaque_fields::Slot` stay in the island of the library that declares it
    println!("{label}");
}
