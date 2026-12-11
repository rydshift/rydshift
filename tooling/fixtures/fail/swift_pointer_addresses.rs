//@ backend: swift
// Swift holds an integer and a struct by value: a shared reference to one is a copy, which has no
// address to write, and a pointer made of one a function is handed has none to compare by where
// the crate reads such addresses. A pointer to an object of the runtime's is that object, which
// cannot follow a place the function gives a new value whole.

pub struct Point {
    pub x: i32,
}

pub fn shown(value: &u8) -> String {
    format!("{value:p}")
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value Swift holds by value, which has no address
}

pub fn compared(first: &Point, second: &Point) -> bool {
    std::ptr::eq(first, second)
    //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
    //~^^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
}

pub fn replaced() -> usize {
    let mut items = vec![1];
    let at = &raw const items;
    //~^ ERROR rydshift: a raw pointer to an object in a place this function gives a new value whole while the pointer may live, which Swift holds as the object the pointer was made of
    items = vec![2, 3];
    // SAFETY: `at` points at `items`, which is alive.
    unsafe { (*at).len() + items.len() }
}
