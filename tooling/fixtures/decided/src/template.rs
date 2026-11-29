//! `formatting = "template"`, set for the module by its table: `format_args!` is one template
//! literal, with unsupported placeholders rendered individually by the exact formatter.

use std::cell::Cell;
use std::fmt::{self, Write};

/// A point written by its own `Display`, which formats in the module's way too.
struct Point {
    x: i32,
    y: f64,
}

#[derive(Debug)]
#[expect(dead_code, reason = "the fields are observed through derived Debug")]
struct DebugPoint {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// Counts each time it is written, which Rust does once a placeholder, in their order.
struct Counted<'c>(&'c Cell<u32>, &'static str);

impl fmt::Display for Counted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.set(self.0.get() + 1);
        write!(f, "{}#{}", self.1, self.0.get())
    }
}

/// Written with the runtime's formatting, which its own attribute sets back.
#[cfg_attr(rydshift, rydshift_tool::translate(formatting = "exact"))]
fn padded(value: u32) -> String {
    format!("[{value:>5}] {value:?}")
}

pub fn main() {
    let name = "Ada";
    let count: u64 = 18_446_744_073_709_551_615;
    let small: i8 = -128;
    let ratio = 0.1_f64 + 0.2;
    let tiny = 1.0e-7_f32;
    let point = Point { x: -3, y: 2.5 };
    println!("{name} has {count} and {small}");
    let (accented, flag) = ('é', true);
    println!("{accented} {flag} {ratio} {tiny}");
    println!("{point} then {}", Point { x: 0, y: -0.0 });
    println!("{1} before {0}, {0} twice", name, count);
    let calls = Cell::new(0);
    println!("{1} {0} {0}", Counted(&calls, "a"), Counted(&calls, "b"));
    println!("a `backtick`, ${{not}} a hole, a \\ backslash, {{braces}}\r");
    let mut text = String::new();
    let written = write!(text, "{} of {}", 3, name);
    println!("{} {text}", written.is_ok());
    println!("{}", padded(42));
    println!("mixed {name} {name:?} [{count:>#22x}] {small:+05} {ratio:.3}");
    println!("dynamic [{name:*^width$}]", width = 9);
    println!("debug {:#?}", DebugPoint { x: 3, y: -4 });
    let joined = format!("{}-{}", String::from("left"), 'r');
    println!("{joined}");
}

pub fn panic_case_message() {
    let limit = 7;
    panic!("the limit {limit} is {} short", Point { x: 1, y: 0.5 });
}
