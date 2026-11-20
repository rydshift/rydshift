//@ backend: swift
// A function pointer's `Debug` writes its address, which generated code does not have.

pub fn show() {
    let pointer: fn() = show;
    println!("{:?}", pointer);
    //~^ ERROR rydshift: the Swift back end does not translate the standard library's `Debug` of this type
}
