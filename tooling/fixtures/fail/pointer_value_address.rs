//@ backend: typescript
// TypeScript holds an integer by value, and keeps the place a shared reference to one was made of
// where a local, a function's parameter or its result keeps the reference. One the standard
// library gives a closure is the value, which has no address where the crate reads such addresses.

pub fn shown(values: &[u32]) -> String {
    values.first().map_or_else(String::new, |value| format!("{value:p}"))
    //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place TypeScript holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
}

pub fn address(values: &[u32]) -> usize {
    values.iter().max().map_or(0, |value| (&raw const *value).addr())
    //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place TypeScript holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
}
