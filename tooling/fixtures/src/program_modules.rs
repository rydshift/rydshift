mod model {
    pub const DEFAULT_RATE: u32 = 5;
    pub(crate) static APPLICATION: &str = "rydshift-modules";

    #[derive(Debug, Clone, Copy)]
    pub enum Level {
        Low,
        Medium,
        High,
    }

    pub trait Summary {
        const KIND: &'static str;
        fn summary(&self) -> String;
    }

    #[derive(Debug)]
    pub struct Reading {
        pub name: String,
        pub value: i32,
        pub level: Level,
    }

    impl Reading {
        pub const ZERO: i32 = 0;

        pub fn new(name: &str, value: i32, level: Level) -> Self {
            Self {
                name: name.to_owned(),
                value,
                level,
            }
        }
    }

    pub(crate) mod validation {
        use super::{Level, Reading};

        pub(crate) const LIMIT: i32 = 100;

        pub(crate) fn valid(reading: &Reading) -> bool {
            matches!(reading.level, Level::High) || reading.value.abs() <= LIMIT
        }

        pub(super) fn normalized(value: i32) -> i32 {
            value.clamp(-LIMIT, LIMIT)
        }
    }

    pub fn capped(value: i32) -> i32 {
        validation::normalized(value)
    }
}

mod implementation {
    use super::model::{Reading, Summary};

    impl Summary for Reading {
        const KIND: &'static str = "reading";

        fn summary(&self) -> String {
            format!("{}={} ({:?})", self.name, self.value, self.level)
        }
    }
}

mod utilities {
    pub const VERSION: &str = "1.0";

    pub mod math {
        pub const SCALE: i32 = 10;

        pub fn map<T, U>(value: T, function: impl FnOnce(T) -> U) -> U {
            function(value)
        }

        pub(crate) fn scale(value: i32) -> i32 {
            value * SCALE
        }

        mod detail {
            #[derive(Debug)]
            pub(super) struct Label(pub(super) String);

            impl std::fmt::Display for Label {
                fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    self.0.fmt(formatter)
                }
            }
        }

        pub fn label(value: &str) -> impl std::fmt::Display {
            detail::Label(format!("label:{value}"))
        }
    }

    pub mod text {
        use super::math;
        use crate::program_modules::model::Summary;

        pub fn headline<T: Summary>(value: &T) -> String {
            format!("[{}] {}", T::KIND, value.summary())
        }

        pub fn scaled_label(value: i32) -> String {
            format!("{}", math::label(&math::scale(value).to_string()))
        }
    }
}

mod facade {
    pub use super::model::{Level, Reading, Summary};
    pub use super::utilities::{VERSION, math::label, text::headline};
}

mod nested {
    pub const ROOT: &str = "root";

    pub mod first {
        pub const FIRST: &str = "first";

        pub mod second {
            use super::{super::ROOT, FIRST};
            use crate::program_modules::utilities::{
                self,
                math::{self as arithmetic, map as transform},
            };

            pub fn report(value: i32) -> String {
                let mapped = transform(value, arithmetic::scale);
                format!("{ROOT}/{FIRST}/{}:{mapped}", utilities::VERSION)
            }
        }
    }
}

fn kind_of<T: facade::Summary>() -> &'static str {
    T::KIND
}

struct Gauge(u32);

impl Gauge {
    /// Holds a module of its own, which no path from the crate's root names.
    fn tripled(&self) -> u32 {
        mod factor {
            pub const TIMES: u32 = 3;
        }
        self.0 * factor::TIMES
    }
}

pub fn main() {
    use facade::{Level::*, Reading as Measurement};
    use model::Level;

    let readings = [
        Measurement::new("cold", -4, Low),
        Measurement::new("usual", 18, Medium),
        Measurement::new("alert", 140, High),
    ];
    println!(
        "app {} version {} rate {}",
        model::APPLICATION,
        facade::VERSION,
        model::DEFAULT_RATE
    );
    for reading in &readings {
        println!(
            "{} valid {}",
            facade::headline(reading),
            model::validation::valid(reading)
        );
    }
    println!(
        "rename {:?} zero {}",
        Measurement::new("zero", Measurement::ZERO, Level::Low),
        Measurement::ZERO
    );
    println!(
        "reexport {} {}",
        facade::label("public"),
        kind_of::<Measurement>()
    );
    println!("generic {}", utilities::math::map(21, |value| value * 2));
    println!("cross {}", utilities::text::scaled_label(7));
    println!("nested {}", nested::first::second::report(3));
    println!("capped {} {}", model::capped(120), model::capped(-130));
    println!("local {}", Gauge(5).tripled());
}
