// What the standard library's `fmt::Pointer` writes of a box is the address of the allocation it
// owns, and a translated box owns no allocation that has one.

pub fn shown(value: &Box<u8>) -> String {
    format!("{:p}", *value)
    //~^ ERROR rydshift: the standard library's `fmt::Pointer` writes the address of a value
}
