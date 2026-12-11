//! Methods as island functions: of a type's own impl and of a trait's, with a receiver and
//! without one. The export of each is written into the module of its impl. An impl that writes
//! no method, of a trait whose supertrait's impl for the type only the island runs, runs only
//! there too: its record holds the supertrait's, as a derive's impl of its trait does.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

#[derive(Debug, Clone)]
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

#[derive(Debug)]
struct Square(f64);

#[derive(Debug)]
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
    #[derive(Debug)]
    pub struct Meter {
        pub reading: i64,
    }

    impl Meter {
        pub fn doubled(&self) -> i64 {
            let _ = std::ptr::null::<u8>().wrapping_add(0);
            self.reading * 2
        }
    }

    pub mod deeper {
        /// An impl in another module than its type, which it names from where it is.
        impl super::Meter {
            pub fn halved(&self) -> i64 {
                let _ = std::ptr::null::<u8>().wrapping_add(0);
                self.reading / 2
            }
        }

        impl crate::island_methods::Shape for super::Meter {
            fn area(&self) -> f64 {
                let _ = std::ptr::null::<u8>().wrapping_add(0);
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

/// Reaches each shape's methods through its trait, as generic code does.
fn measured<Measured: Shape>(shape: &Measured) -> String {
    format!("{} with {} sides", shape.described(), Measured::sides())
}

/// A trait whose impl for `Options` only the island runs.
trait Described {
    fn describe() -> String;
}

/// A trait whose impl for `Options` writes no method of its own.
trait Usage: Described {
    fn usage() -> String {
        format!("usage: {}", Self::describe())
    }
}

struct Options;

impl Described for Options {
    fn describe() -> String {
        set_aside!();
        "options".to_string()
    }
}

impl Usage for Options {}

fn island_usage() -> String {
    set_aside!();
    Options::usage()
}

pub fn main() {
    println!("{}", island_usage());
    let counter = Counter::new(3);
    println!("new: {:?} peek {}", counter, counter.peek());
    let later = counter.clone().advanced(4);
    println!("advanced: {:?} and the first is {:?}", later, counter);
    println!(
        "ahead: {} {}",
        later.ahead_of(&counter),
        counter.ahead_of(&later)
    );
    println!("match: {} {}", later.r#match(12), later.r#match(13));
    println!("summary: {}", later.summary());
    println!("starting at: {:?}", Counter::starting_at(40));
    println!("width: {}", Counter::width());
    println!("square: {}", measured(&Square(1.5)));
    println!("circle: {}", measured(&Circle { radius: 2.0 }));
    let meter = inner::Meter { reading: 21 };
    println!(
        "meter: {} {} {}",
        meter.doubled(),
        meter.halved(),
        measured(&meter)
    );
    let shapes: [&dyn Shape; 2] = [&Square(2.0), &Circle { radius: 1.0 }];
    for shape in shapes {
        println!("through an object: {} {}", shape.name(), shape.area());
    }
}

pub fn panic_case_overflow_in_a_method() {
    Counter::starting_at(u32::MAX).advanced(1);
}
