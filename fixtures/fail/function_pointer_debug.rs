//@ backend: typescript
// A function pointer's `Debug` writes its address, which generated code does not have.

pub fn show() {
    let pointer: fn() = show;
    println!("{:?}", pointer);
    //~^ ERROR rydshift: formatting this type with `{:?}` is not generated
}
