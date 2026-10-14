//! Items reach each other across modules by every path Rust allows, and items of one name in
//! different modules stay apart.

mod shapes {
    pub(crate) fn area(width: u32, height: u32) -> u32 {
        width * height
    }

    pub(super) const UNIT: u32 = 1;

    pub mod round {
        pub(in crate::module_visibility) fn area(radius: u32) -> u32 {
            3 * radius * radius
        }

        pub fn describe() -> String {
            format!("round {} {}", self::area(2), super::area(2, 3))
        }

        pub(crate) mod deeper {
            pub fn reach() -> u32 {
                super::super::UNIT + crate::module_visibility::shapes::area(1, 1) + super::area(1)
            }
        }
    }

    fn hidden() -> &'static str {
        "hidden"
    }

    pub fn reveal() -> &'static str {
        hidden()
    }
}

mod naming {
    pub fn area() -> &'static str {
        "naming area"
    }

    pub use super::shapes::round::describe as round_description;

    pub struct Counter {
        pub(crate) value: u32,
        step: u32,
    }

    impl Counter {
        pub fn new(step: u32) -> Self {
            Counter { value: 0, step }
        }

        pub fn tick(&mut self) {
            self.value += self.step;
        }
    }
}

use naming::{Counter, round_description};
use shapes::round::deeper;

pub fn main() {
    println!("{}", shapes::area(4, 5));
    println!("{}", shapes::round::area(3));
    println!("{}", naming::area());
    println!("{}", round_description());
    println!("{}", deeper::reach());
    println!("{}", shapes::reveal());
    println!("{}", shapes::UNIT);
    let mut counter = Counter::new(3);
    counter.tick();
    counter.tick();
    println!("{}", counter.value);
}
