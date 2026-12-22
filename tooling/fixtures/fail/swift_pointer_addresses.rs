//@ backend: swift
// Swift holds a struct by value, and keeps where a reference to one lies where a borrow, a call or
// a pattern the driver lays out made it. What a pattern binds behind a reference that is itself a
// part of what is matched is laid out by none of them, so it has no address to write.

pub struct Point {
    pub x: i32,
}

pub fn bound(row: Option<&[Point]>) -> String {
    match row {
        Some([first, ..]) => format!("{first:p}"),
        //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
        Some([]) | None => String::new(),
    }
}
