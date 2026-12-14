//@ backend: typescript
// What the standard library's `fmt::Pointer` writes of a box is the address of the allocation it
// owns, and TypeScript holds a boxed integer as the integer, and a boxed closure as the function.

pub fn shown(value: &Box<u8>) -> String {
    format!("{:p}", *value)
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address
}

pub fn called(value: &Box<dyn Fn() -> u8>) -> String {
    format!("{:p}", *value)
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address
}
