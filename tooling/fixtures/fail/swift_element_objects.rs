//@ backend: swift
// Swift holds a string as an object of its runtime's, and a pointer to one as the object, so a
// slice of strings with no elements has no first one for `as_ptr` to give.

pub fn first(names: &[String]) -> *const String {
    names.as_ptr()
    //~^ ERROR rydshift: `as_ptr` of a slice of objects, a pointer to one of which Swift holds as the object, which a slice with no elements has none of
}
