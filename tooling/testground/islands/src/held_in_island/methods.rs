//! Methods of a type's own impl and of a trait's that run in the island.

use crate::aside::set_aside;

#[derive(Clone, Debug)]
struct Counter {
    count: u32,
    step: u8,
}

impl Counter {
    /// Translated.
    fn new(step: u8) -> Self {
        Counter { count: 0, step }
    }

    fn starting_at(count: u32) -> Counter {
        set_aside!();
        Counter { count, step: 1 }
    }

    fn width() -> u32 {
        std::mem::size_of::<u32>() as u32
    }

    fn peek(&self) -> u32 {
        set_aside!();
        self.count + u32::from(self.step)
    }

    fn advanced(self, times: u32) -> Self {
        set_aside!();
        Counter {
            count: self.count + times * u32::from(self.step),
            step: self.step,
        }
    }

    fn ahead_of(&self, other: &Counter) -> bool {
        set_aside!();
        self.count > other.count
    }

    fn r#match(&self, r#type: u32) -> bool {
        set_aside!();
        self.count == r#type
    }

    /// Translated, and reaches the island through the methods above.
    fn summary(&self) -> String {
        format!("{} then {}", self.count, self.peek())
    }
}

trait Shape {
    fn area(&self) -> f64;

    fn name(&self) -> String;

    fn sides() -> u8
    where
        Self: Sized;

    /// Translated for every shape.
    fn described(&self) -> String {
        format!("{} of {}", self.name(), self.area())
    }
}

struct Square(f64);

struct Circle {
    radius: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        set_aside!();
        self.0 * self.0
    }

    /// Translated, beside methods of the same impl that are not.
    fn name(&self) -> String {
        String::from("square")
    }

    fn sides() -> u8 {
        set_aside!();
        4
    }
}

impl Shape for Circle {
    /// Translated.
    fn area(&self) -> f64 {
        self.radius * self.radius * 3.0
    }

    fn name(&self) -> String {
        set_aside!();
        format!("circle of {}", self.radius)
    }

    fn sides() -> u8 {
        0
    }
}

mod inner {
    pub struct Meter {
        pub reading: i64,
    }

    impl Meter {
        pub fn doubled(&self) -> i64 {
            crate::aside::set_aside!();
            self.reading * 2
        }
    }

    pub mod deeper {
        /// An impl in another module than its type, which it names from where it is.
        impl super::Meter {
            pub fn halved(&self) -> i64 {
                crate::aside::set_aside!();
                self.reading / 2
            }
        }

        impl crate::held_in_island::methods::Shape for super::Meter {
            fn area(&self) -> f64 {
                crate::aside::set_aside!();
                self.reading as f64
            }

            fn name(&self) -> String {
                String::from("meter")
            }

            fn sides() -> u8 {
                1
            }
        }
    }
}

fn measured<Measured: Shape>(shape: &Measured) -> String {
    format!("{} with {} sides", shape.described(), Measured::sides())
}

pub(super) fn methods() {
    let counter = Counter::new(3);
    let later = counter.clone().advanced(4);
    println!(
        "{counter:?} {} {later:?} {} {}",
        counter.peek(),
        later.ahead_of(&counter),
        counter.ahead_of(&later)
    );
    println!(
        "{} {} {} {:?} {}",
        later.r#match(12),
        later.r#match(13),
        later.summary(),
        Counter::starting_at(40),
        Counter::width()
    );
    let meter = inner::Meter { reading: 21 };
    println!(
        "{} | {} | {} {} {}",
        measured(&Square(1.5)),
        measured(&Circle { radius: 2.0 }),
        meter.doubled(),
        meter.halved(),
        measured(&meter)
    );
    let shapes: [&dyn Shape; 2] = [&Square(2.0), &Circle { radius: 1.0 }];
    for shape in shapes {
        println!("{} {}", shape.name(), shape.area());
    }
}

pub(super) fn overflow() {
    Counter::starting_at(u32::MAX).advanced(1);
}
