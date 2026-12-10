//! `type_name` and `type_name_of_val` of types a call names in full, and of the type parameters
//! of generic code, which reads them of what its callers hand it: primitives, text, slices,
//! references, tuples, arrays, structs and enums of the crate and of the library, trait objects,
//! function pointers and closures. `type_name_of_val` evaluates what it is handed.

use std::any::{type_name, type_name_of_val};
use std::collections::HashMap;
use std::fmt::Debug;

struct Point<T> {
    x: T,
    y: T,
}

enum Shape {
    Circle(f64),
    Square(f64),
}

fn generic<T>() -> &'static str {
    type_name::<T>()
}

fn of_value<T: ?Sized>(value: &T) -> &'static str {
    type_name_of_val(value)
}

fn nested<T>() -> String {
    format!("{} in {}", type_name::<T>(), type_name::<Vec<T>>())
}

fn counted() -> u32 {
    println!("evaluated");
    3
}

pub fn main() {
    println!("{}", type_name::<u8>());
    println!("{}", type_name::<str>());
    println!("{}", type_name::<&'static [i64]>());
    println!("{}", type_name::<(bool, char)>());
    println!("{}", type_name::<[u16; 4]>());
    println!("{}", type_name::<Point<f32>>());
    println!("{}", type_name::<Shape>());
    println!("{}", type_name::<HashMap<String, Vec<Option<u8>>>>());
    println!("{}", type_name::<dyn Debug + Send>());
    println!("{}", type_name::<fn(i32) -> bool>());
    println!("{}", generic::<Point<u64>>());
    println!("{}", generic::<&mut Shape>());
    println!("{}", nested::<Option<String>>());
    let text = "hi";
    println!("{}", type_name_of_val(text));
    println!("{}", type_name_of_val(&text));
    println!("{}", of_value(&[1_u8, 2, 3][..]));
    let point = Point { x: 1, y: 2 };
    println!("{} {} {}", of_value(&point), point.x, point.y);
    let shapes = [Shape::Circle(1.5), Shape::Square(2.0)];
    for shape in &shapes {
        match shape {
            Shape::Circle(radius) => println!("{} {radius}", of_value(shape)),
            Shape::Square(side) => println!("{} {side}", of_value(shape)),
        }
    }
    let closure = |value: u8| value + 1;
    println!("{} {}", type_name_of_val(&closure), closure(1));
    println!("{}", type_name_of_val(&counted()));
}
