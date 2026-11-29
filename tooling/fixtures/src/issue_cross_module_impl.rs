//! A type's own impl written in another module than the type. Its methods are the type's
//! all the same, and what they name is named from where the impl is written.

mod shapes {
    #[derive(Debug, Clone)]
    pub struct Meter {
        pub reading: i64,
        calls: u32,
    }

    impl Meter {
        pub fn new(reading: i64) -> Self {
            Meter { reading, calls: 0 }
        }

        pub fn calls(&self) -> u32 {
            self.calls
        }

        /// Reaches a method of the impl in the module below.
        pub fn summary(&self) -> String {
            format!("{} read {} times", self.scaled(), self.calls())
        }
    }

    pub mod scaling {
        use super::Meter;

        const FACTOR: i64 = 3;

        fn bounded(value: i64) -> i64 {
            value.clamp(-100, 100)
        }

        impl Meter {
            /// Names a constant and a function of its own module, and a field no other
            /// module can.
            pub fn scaled(&self) -> i64 {
                bounded(self.reading * FACTOR) + i64::from(self.calls)
            }

            pub fn read(&mut self) -> i64 {
                self.calls += 1;
                self.reading
            }

            pub fn zero() -> Meter {
                Meter::new(0)
            }
        }
    }
}

mod elsewhere {
    use crate::issue_cross_module_impl::shapes::Meter;

    pub enum Level {
        Low,
        High(i64),
    }

    /// An impl of a type of another branch of the crate altogether.
    impl Meter {
        pub fn level(&self) -> Level {
            if self.reading > 10 {
                Level::High(self.reading - 10)
            } else {
                Level::Low
            }
        }
    }

    impl Level {
        pub fn described(&self) -> String {
            match self {
                Level::Low => String::from("low"),
                Level::High(by) => format!("high by {by}"),
            }
        }
    }
}

use shapes::Meter;

pub fn main() {
    let mut meter = Meter::new(7);
    println!("scaled: {}", meter.scaled());
    println!("read: {} {}", meter.read(), meter.read());
    println!("calls: {}", meter.calls());
    println!("scaled again: {}", meter.scaled());
    println!("summary: {}", meter.summary());
    println!("level: {}", meter.level().described());
    println!("zero: {:?}", Meter::zero());
    let high = Meter::new(500);
    println!("bounded: {}", high.scaled());
    println!("level: {}", high.level().described());
    let by_path = shapes::Meter::scaled;
    println!("as a value: {}", by_path(&high));
}
