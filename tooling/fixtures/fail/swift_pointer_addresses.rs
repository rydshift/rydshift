//@ backend: swift
// Swift holds a struct by value, and keeps where a reference to one lies where the driver lays
// out what it is borrowed from. One an option's `as_ref` or a cell's guard gives has no layout
// the driver hands, so it has no address to write or compare by.

use std::cell::RefCell;

pub struct Point {
    pub x: i32,
}

pub fn optional(held: &Option<Point>) -> String {
    held.as_ref().map_or_else(String::new, |point| format!("{point:p}"))
    //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
}

pub fn celled(cell: &RefCell<Point>) -> String {
    let borrowed = cell.borrow();
    format!("{:p}", &*borrowed)
    //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
    //~^^ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
}
