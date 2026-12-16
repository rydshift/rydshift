//@ backend: swift
// Swift holds an integer and a struct by value, and keeps the place a shared reference to one was
// made of where a local, a function's parameter or its result keeps the reference. One the
// standard library gives a closure is the value, which has no address to write or compare by.

pub struct Point {
    pub x: i32,
}

pub fn shown(values: &[u8]) -> String {
    values.first().map_or_else(String::new, |value| format!("{value:p}"))
    //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
}

pub fn compared(points: &[Point]) -> bool {
    points.first().is_some_and(|first| points.iter().any(|point| std::ptr::eq(point, first)))
    //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
    //~^^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
}
