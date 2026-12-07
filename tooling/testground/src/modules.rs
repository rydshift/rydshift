//! Covers: fixtures::issue_cross_module_impl, fixtures::issue_naming, fixtures::issue_global_names,
//! fixtures::module_visibility, fixtures::program_modules, fixtures::issue_module_cycles.
//! Modules: impls of one type written in its module, a child of it and another branch, each
//! naming what its own module holds; every visibility and path (`self`, `super`, `crate`,
//! `pub(in path)`), re-exports renamed and gathered in a facade, nested `use` groups with `self`
//! and renames, an enum's variants imported together; constants and statics made of each other's
//! across modules that name each other; items of one name in different modules; and names
//! JavaScript keeps for itself, raw identifiers among them, as locals and functions; and a module
//! declared inside a method, which no path names.

mod shapes {
    #[derive(Debug)]
    pub struct Meter {
        pub reading: i64,
        calls: u32,
    }

    impl Meter {
        pub fn new(reading: i64) -> Self {
            Meter { reading, calls: 0 }
        }

        pub fn summary(&self) -> String {
            format!(
                "{} read {} times {}",
                self.scaled(),
                self.calls,
                round::area(1)
            )
        }
    }

    pub(crate) fn area(width: u32, height: u32) -> u32 {
        width * height
    }

    pub(super) const UNIT: u32 = 1;

    pub mod round {
        use super::Meter;

        const FACTOR: i64 = 3;

        fn bounded(value: i64) -> i64 {
            value.clamp(-100, 100)
        }

        impl Meter {
            pub fn scaled(&self) -> i64 {
                bounded(self.reading * FACTOR) + i64::from(self.calls)
            }

            pub fn read(&mut self) -> i64 {
                self.calls += 1;
                self.reading
            }
        }

        pub(in crate::modules) fn area(radius: u32) -> u32 {
            3 * radius * radius
        }

        pub fn describe() -> String {
            format!("round {} {}", self::area(2), super::area(2, 3))
        }

        pub(crate) mod deeper {
            pub fn reach() -> u32 {
                super::super::UNIT + crate::modules::shapes::area(1, 1) + super::area(1)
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

mod elsewhere {
    use crate::modules::shapes::Meter;

    pub enum Level {
        Low,
        High(i64),
    }

    impl Meter {
        pub fn level(&self) -> Level {
            if self.reading > 10 {
                Level::High(self.reading - 10)
            } else {
                Level::Low
            }
        }
    }

    pub fn area() -> &'static str {
        "elsewhere area"
    }
}

mod model {
    pub const DEFAULT_RATE: u32 = 5;
    pub(crate) static APPLICATION: &str = "rydshift-modules";

    #[derive(Clone, Copy, Debug)]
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
        pub fn map<T, U>(value: T, function: impl FnOnce(T) -> U) -> U {
            function(value)
        }

        pub(crate) fn scale(value: i32) -> i32 {
            value * 10
        }

        mod detail {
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
        use crate::modules::model::Summary;

        pub fn headline<T: Summary>(value: &T) -> String {
            format!(
                "[{}] {} {}",
                T::KIND,
                value.summary(),
                math::label(&math::scale(7).to_string())
            )
        }
    }
}

mod facade {
    pub use super::model::{Level, Reading, Summary};
    pub use super::shapes::round::describe as round_description;
    pub use super::utilities::{VERSION, math::label, text::headline};
}

mod nested {
    pub const ROOT: &str = "root";

    pub mod first {
        pub const FIRST: &str = "first";

        pub mod second {
            use super::{super::ROOT, FIRST};
            use crate::modules::utilities::{
                self,
                math::{self as arithmetic, map as transform},
            };

            pub fn report(value: i32) -> String {
                format!(
                    "{ROOT}/{FIRST}/{}:{}",
                    utilities::VERSION,
                    transform(value, arithmetic::scale)
                )
            }
        }
    }
}

mod first {
    pub const BASE: u32 = 7;
    pub const DOUBLED: u32 = super::second::OFFSET * 2;

    pub fn describe() -> String {
        format!("first {BASE} {DOUBLED} {}", super::second::describe())
    }
}

mod second {
    pub const OFFSET: u32 = super::first::BASE + 1;
    pub static TABLE: [u32; 3] = [super::first::BASE, OFFSET, super::first::DOUBLED];

    pub fn describe() -> String {
        format!("second {OFFSET} {}", TABLE.iter().sum::<u32>())
    }
}

fn kind_of<T: facade::Summary>() -> &'static str {
    T::KIND
}

struct Generator {
    value: u32,
}

fn console(value: u32) -> u32 {
    value + 1
}

fn require(name: &str) -> usize {
    name.len()
}

fn new(value: i32) -> i32 {
    value * 2
}

fn reserved() {
    let eval = 2;
    let arguments = 3;
    let undefined = 5;
    let window = Generator {
        value: eval + arguments,
    };
    let process = console(undefined);
    let module = require("module");
    let this = 3;
    let class = 4;
    let function = 5;
    let var = 6;
    let delete = 7;
    let r#typeof = 8;
    let r#yield = 9;
    let r#await = 10;
    let _x = 3;
    let (x_1, x1) = (10, 20);
    let (flag, other, number, x) = (std::hint::black_box(true), false, 1, 3_i32);
    println!(
        "{} {} {} {}",
        -x.pow(2),
        !(flag && other) || number > 0,
        (number == 1) == flag,
        (number as f64 + 0.5) * 2.0
    );
    println!(
        "{eval} {arguments} {undefined} {} {process} {module} {:?} {} {} {x_1} {x1}",
        window.value,
        (
            this, class, function, var, delete, r#typeof, r#yield, r#await
        ),
        _x + 1,
        new(4)
    );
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
    use facade::Level::{High, Low, Medium};
    use facade::Reading as Measurement;
    use shapes::Meter;

    let mut meter = Meter::new(7);
    println!(
        "{} {} {} {}",
        meter.scaled(),
        meter.read(),
        meter.read(),
        meter.summary()
    );
    let high = Meter::new(500);
    let by_path = shapes::Meter::scaled;
    for level in [meter.level(), high.level()] {
        match level {
            elsewhere::Level::Low => print!("low "),
            elsewhere::Level::High(by) => print!("high by {by} "),
        }
    }
    println!("{} {meter:?}", by_path(&high));
    println!(
        "{} {} {} {} {}",
        shapes::area(4, 5),
        shapes::round::area(3),
        elsewhere::area(),
        facade::round_description(),
        shapes::round::deeper::reach()
    );
    println!(
        "{} {} {} {} {}",
        shapes::reveal(),
        shapes::UNIT,
        model::APPLICATION,
        facade::VERSION,
        model::DEFAULT_RATE
    );
    let readings = [
        Measurement::new("cold", -4, Low),
        Measurement::new("usual", 18, Medium),
        Measurement::new("alert", 140, High),
    ];
    for reading in &readings {
        println!(
            "{} {}",
            facade::headline(reading),
            model::validation::valid(reading)
        );
    }
    println!(
        "{:?} {} {} {}",
        Measurement::new("zero", Measurement::ZERO, model::Level::Low),
        facade::label("public"),
        kind_of::<Measurement>(),
        utilities::math::map(21, |value| value * 2)
    );
    println!(
        "{} {} {}",
        nested::first::second::report(3),
        model::capped(120),
        model::capped(-130)
    );
    println!("{} {:?}", first::describe(), second::TABLE);
    reserved();
    println!("{}", Gauge(5).tripled());
}
