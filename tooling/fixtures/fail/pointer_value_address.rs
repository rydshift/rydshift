//@ backend: typescript
// TypeScript holds an integer by value, so a pointer to one is the place it is in, which is no
// object and has no address to write, read or compare.

pub fn shown(value: &u32) -> String {
    format!("{value:p}")
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address
}

pub fn address(value: &u32) -> usize {
    &raw const *value as usize
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address
}
