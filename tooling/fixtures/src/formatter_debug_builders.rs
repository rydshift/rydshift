//! A `Debug` impl written with the formatter's builders writes what Rust's do, compact and
//! pretty, passing the formatter's options to each field.

use std::fmt;

struct Point {
    x: f64,
    y: f64,
}

impl fmt::Debug for Point {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Point")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}

struct Pair(u8, &'static str);

impl fmt::Debug for Pair {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("Pair")
            .field(&self.0)
            .field(&self.1)
            .finish()
    }
}

struct Bag(Vec<u8>);

impl fmt::Debug for Bag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.0.iter()).finish()
    }
}

struct Table(Vec<(&'static str, i32)>);

impl fmt::Debug for Table {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_map()
            .entries(self.0.iter().map(|(key, value)| (key, value)))
            .finish()
    }
}

struct Tags(Vec<char>);

impl fmt::Debug for Tags {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_set().entries(self.0.iter()).finish()
    }
}

struct Secret {
    shown: u8,
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Secret")
            .field("shown", &self.shown)
            .finish_non_exhaustive()
    }
}

pub fn main() {
    let point = Point { x: 1.5, y: -2.0 };
    println!("{point:?}");
    println!("{point:#?}");
    println!("{point:.2?}");
    println!("{:?} {:#?}", Pair(7, "seven"), Pair(1, "one"));
    println!("{:?} {:#?}", Bag(vec![1, 2]), Bag(vec![]));
    println!("{:?}", Table(vec![("a", 1), ("b", -2)]));
    println!("{:#?}", Table(vec![("a", 1)]));
    println!("{:?} {:#?}", Tags(vec!['x', 'y']), Secret { shown: 3 });
    println!("{:5?}|{:<8?}|", Pair(2, "x"), Bag(vec![4]));
}
