//@ backend: swift
// A slice's mutable chunks write the address of the slice they window as their `Debug`, and Swift
// holds an array by value.

pub fn shown() -> String {
    let mut values = [1, 2, 3];
    format!("{:?}", values.chunks_mut(2))
    //~^ ERROR rydshift: the Swift back end does not translate the standard library's `Debug` of this type
}
