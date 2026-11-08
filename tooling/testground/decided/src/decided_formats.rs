//! Covers: fixtures_decided::single, fixtures_decided::template.
//! The back end's own decisions, set by a module's table and set back by an item's attribute:
//! `f32 = "f64"`, where an `f32`'s arithmetic and casts are not rounded (what is computed is
//! exact in either width, but the item set back to `exact` drifts as Rust's does); and
//! `formatting = "template"`, where `format_args!` is one template literal and what it cannot
//! write is written by the exact formatter, each argument once, in order.

pub fn main() {
    single::run();
    template::run();
}

pub fn panic_case_message() {
    template::message();
}

mod single {
    fn scaled(value: f32) -> f32 {
        value * 2.5 - 1.25
    }

    /// Ten additions of a tenth, which drift from one only when each is rounded to an `f32`.
    #[cfg_attr(rydshift, rydshift_tool::translate(f32 = "exact"))]
    fn drifted() -> f32 {
        let mut total = 0.0_f32;
        for _ in 0..10 {
            total += 0.1;
        }
        total
    }

    pub fn run() {
        println!(
            "{} {} {} {}",
            scaled(3.0),
            0.5_f32 + 0.25_f32,
            16_777_216_i32 as f32 * 0.5,
            drifted()
        );
    }
}

mod template {
    use std::cell::Cell;
    use std::fmt::{self, Write};

    struct Point {
        x: i32,
        y: f64,
    }

    impl fmt::Display for Point {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(formatter, "({}, {})", self.x, self.y)
        }
    }

    #[derive(Debug)]
    #[expect(dead_code, reason = "the fields are read through the derived `Debug`")]
    struct DebugPoint {
        x: i32,
        y: i32,
    }

    /// Counts each time it is written, which Rust does once a placeholder, in their order.
    struct Counted<'counter>(&'counter Cell<u32>, &'static str);

    impl fmt::Display for Counted<'_> {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            self.0.set(self.0.get() + 1);
            write!(formatter, "{}#{}", self.1, self.0.get())
        }
    }

    #[cfg_attr(rydshift, rydshift_tool::translate(formatting = "exact"))]
    fn padded(value: u32) -> String {
        format!("[{value:>5}] {value:?}")
    }

    pub fn run() {
        let name = "Ada";
        let count: u64 = 18_446_744_073_709_551_615;
        let small: i8 = -128;
        let ratio = 0.1_f64 + 0.2;
        let (accented, flag, tiny) = ('é', true, 1.0e-7_f32);
        println!("{name} has {count} and {small} {accented} {flag} {ratio} {tiny}");
        println!(
            "{} then {}",
            Point { x: -3, y: 2.5 },
            Point { x: 0, y: -0.0 }
        );
        let calls = Cell::new(0);
        println!(
            "{1} before {0}, {0} twice {3} {2} {2}",
            name,
            count,
            Counted(&calls, "a"),
            Counted(&calls, "b")
        );
        println!("a `backtick`, ${{not}} a hole, a \\ backslash, {{braces}}\r");
        let mut text = String::new();
        let written = write!(text, "{} of {}", 3, name);
        println!("{} {text} {}", written.is_ok(), padded(42));
        println!(
            "mixed {name} {name:?} [{count:>#22x}] {small:+05} {ratio:.3} [{name:*^width$}]",
            width = 9
        );
        let joined = format!("{}-{}", String::from("left"), 'r');
        println!("debug {:#?} {joined}", DebugPoint { x: 3, y: -4 });
    }

    pub fn message() {
        let limit = 7;
        panic!("the limit {limit} is {} short", Point { x: 1, y: 0.5 });
    }
}
