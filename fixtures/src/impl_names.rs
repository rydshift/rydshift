//! Impls beside items named as generated code names an impl: a function named for the module's
//! first impl, written before it and after it, and impls of types declared in the bodies of two
//! functions, each its own in the module.

trait Spoken {
    fn spoken(&self) -> String;
}

fn impl0() -> u32 {
    10
}

struct First(u8);

impl Spoken for First {
    fn spoken(&self) -> String {
        format!("first {}", self.0)
    }
}

impl Spoken for u8 {
    fn spoken(&self) -> String {
        format!("byte {self}")
    }
}

fn impl1() -> u32 {
    11
}

fn left() -> String {
    struct Held;
    impl Spoken for Held {
        fn spoken(&self) -> String {
            String::from("left")
        }
    }
    Held.spoken()
}

fn right() -> String {
    struct Held;
    impl Spoken for Held {
        fn spoken(&self) -> String {
            String::from("right")
        }
    }
    Held.spoken()
}

/// What each of `items` says, through the bound.
fn all_spoken<T: Spoken>(items: &[T]) -> Vec<String> {
    items.iter().map(Spoken::spoken).collect()
}

pub fn main() {
    println!("{} {}", impl0(), impl1());
    println!("{}", First(1).spoken());
    println!("{}", 2u8.spoken());
    println!("{:?}", all_spoken(&[First(3), First(4)]));
    println!("{:?}", all_spoken(&[5u8]));
    println!("{} {}", left(), right());
}
