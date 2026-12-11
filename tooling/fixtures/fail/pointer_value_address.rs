//@ backend: typescript
// TypeScript holds an integer by value: a shared reference to one is a copy, which has no address
// to write, and a pointer made of one a function is handed has none to read where the crate reads
// such addresses.

pub fn shown(value: &u32) -> String {
    format!("{value:p}")
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address
}

pub fn address(value: &u32) -> usize {
    &raw const *value as usize
    //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place TypeScript holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
}
