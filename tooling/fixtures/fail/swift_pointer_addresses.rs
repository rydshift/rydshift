//@ backend: swift
// Swift holds a struct by value, and keeps where a reference to one lies where a borrow, a call or
// a pattern the driver lays out made it. A pattern on the slice a call gives would have to make the
// call again to ask it where its elements lie, so what it binds has no address to write.

pub struct Point {
    pub x: i32,
}

pub fn bound(row: &[Point]) -> String {
    match row.split_at(1).1 {
        [first, ..] => format!("{first:p}"),
        //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
        [] => String::new(),
    }
}
