//! `[island]` sets items aside by path. A path that names nothing, an item that is not a
//! function, a function an island cannot be named by, or a path several items have is an
//! error with no place in the source; a function set aside that cannot cross is an error at it.
//~? ERROR rydshift: `[island]` sets `island_config_paths::missing` aside, and the crate has no function of that path
//~? ERROR rydshift: `[island]` sets `island_config_paths::nowhere` aside, and the crate has no module of that path
//~? ERROR rydshift: `[island]` sets `island_config_paths::identity` aside, and it cannot be set aside by name: it is generic
//~? ERROR rydshift: `[island]` sets `island_config_paths::LIMIT` aside, and it cannot be set aside by name: it is a constant
//~? ERROR rydshift: `[island]` sets `island_config_paths::outer::inner` aside, and it cannot be set aside by name: it is declared in a function
//~? ERROR rydshift: `[island]` sets `island_config_paths::Shape::area` aside, and it cannot be set aside by name: it is a method its trait provides
//~? ERROR rydshift: `[island]` sets `island_config_paths::Point::fmt` aside, and 2 items have that path

use std::collections::HashMap;
use std::fmt;

pub const LIMIT: u32 = 10;

pub fn identity<T>(value: T) -> T {
    value
}

pub fn outer() -> u32 {
    fn inner() -> u32 {
        LIMIT
    }
    inner()
}

pub trait Shape {
    fn area(&self) -> f64 {
        0.0
    }
}

pub struct Point {
    pub x: i32,
}

impl Shape for Point {}

impl fmt::Display for Point {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({})", self.x)
    }
}

impl fmt::Debug for Point {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Point({})", self.x)
    }
}

pub fn total(counts: &HashMap<String, u32>) -> u32 {
    //~^ ERROR rydshift: `[island]` sets `total` aside, and it cannot be an island function: its parameter `counts` is a `&std::collections::HashMap<std::string::String, u32>`, and a `std::collections::HashMap<std::string::String, u32>` does not cross
    counts.values().sum()
}

pub fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().map(|byte| u32::from(*byte)).sum()
}
