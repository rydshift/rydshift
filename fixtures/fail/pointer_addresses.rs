// What the standard library's `fmt::Pointer` writes is the address of a value: JavaScript has no
// address of any value, and a Swift value is copied wherever it goes, so no translated value has one.

pub fn shown(value: &u8) -> String {
    format!("{value:p}")
    //~^ ERROR rydshift: the standard library's `fmt::Pointer` writes the address of a value
}
