//@ backend: swift
// Swift holds a struct by value, and keeps where a reference to one lies where a borrow or a call
// the driver lays out made it. A reference a pattern binds is made by neither, so it has no
// address to write.

pub struct Point {
    pub x: i32,
}

pub fn bound(held: &Option<Point>) -> String {
    match held {
        Some(point) => format!("{point:p}"),
        //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
        None => String::new(),
    }
}
