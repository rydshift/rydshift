//@ backend: typescript
// TypeScript holds text as a string, which lies nowhere: the address of the bytes of what it was
// made of is not kept with it.

pub fn shown(value: &str) -> String {
    format!("{value:p}")
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address
}
