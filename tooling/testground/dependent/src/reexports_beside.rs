//! Covers: fixtures_dependent::reexported_paths, fixtures_dependency::planned.
//! What a module re-exports with `pub use`, which whoever imports its output reaches at the
//! module's own path: this module's entries are all declared in another, as is every item beside
//! them, of each kind and of a linked crate too. Modules are re-exported whole, one of the crate's
//! under another path, one inside itself and one of a linked crate. A linked crate's trait is
//! re-exported that nothing else reaches, with the types only its requirements name.

mod declared {
    use std::cell::Cell;
    use std::fmt::{Debug, Display};

    /// A type with functions, one without and a generic one.
    #[derive(Debug, Default)]
    pub struct Tally {
        count: u32,
    }

    impl Tally {
        pub const STEP: u32 = 3;

        pub fn advance(&mut self) -> u32 {
            self.count += Self::STEP;
            self.count
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Level {
        Low,
        High,
    }

    #[derive(Debug)]
    pub struct Pair<First, Second> {
        pub first: First,
        pub second: Second,
    }

    pub type Same<Part> = Pair<Part, Part>;

    pub trait Named {
        const KIND: &'static str;
        type Label: Display;

        fn label(&self) -> Self::Label;
    }

    impl Named for Level {
        const KIND: &'static str = "level";
        type Label = &'static str;

        fn label(&self) -> &'static str {
            match self {
                Level::Low => "low",
                Level::High => "high",
            }
        }
    }

    pub trait Spoken {
        fn spoken(&self) -> String;
    }

    impl Spoken for Tally {
        fn spoken(&self) -> String {
            format!("tallied {}", self.count)
        }
    }

    pub const LIMIT: u8 = 9;
    pub const EMPTY: Vec<u8> = Vec::new();
    pub static TITLE: &str = "declared";
    pub static mut WRITTEN: u32 = 1;

    thread_local! {
        pub static SEEN: Cell<u32> = const { Cell::new(0) };
    }

    /// Replaces what `place` holds, which is handed to the function as a place.
    pub fn replaced<Value: Debug>(place: &mut Value, value: Value) -> Value {
        std::mem::replace(place, value)
    }

    /// A trait's method and constant, through the witness of a bound.
    pub fn named<Item: Named>(item: &Item) -> String {
        format!("{} {}", Item::KIND, item.label())
    }

    pub fn sorted<Item: Ord + Debug, const COUNT: usize>(
        mut items: [Item; COUNT],
    ) -> [Item; COUNT] {
        items.sort_unstable();
        items
    }

    pub async fn awaited(value: u32) -> u32 {
        value + 1
    }

    #[track_caller]
    pub fn located(index: usize) -> u8 {
        [1_u8, 2][index]
    }

    pub async fn main() {
        let mut tally = Tally::default();
        tally.advance();
        println!("{} {:?}", tally.advance(), tally);
        println!("{} {}", named(&Level::High), named(&Level::Low));
        let spoken: &dyn Spoken = &tally;
        println!("{}", spoken.spoken());
        let pair: Same<u8> = Pair {
            first: 1,
            second: LIMIT,
        };
        println!("{pair:?} {:?} {TITLE}", EMPTY);
        let mut held = String::from("old");
        println!("{} {held}", replaced(&mut held, String::from("new")));
        println!("{:?} {}", sorted([3, 1, 2]), awaited(4).await);
        SEEN.set(SEEN.get() + 1);
        // SAFETY: the program is of one thread, and nothing else reads or writes the static.
        unsafe { WRITTEN += 1 };
        // SAFETY: as above.
        println!("{} {}", SEEN.get(), unsafe { WRITTEN });
    }

    pub fn panic_case_reexported() {
        println!("{}", located(2));
    }
}

/// A module with one inside it, both reached at two paths.
pub mod outer {
    pub mod inner {
        pub const DEPTH: u32 = 2;

        pub fn depth() -> u32 {
            DEPTH
        }

        /// The module this one is in, which it holds in turn.
        pub use super::super::outer;
    }

    pub fn name() -> &'static str {
        "outside"
    }
}

pub use self::outer as renamed;

/// Items by glob, a type and a function of one name, and one under a name of its own.
pub mod gathered {
    pub use super::declared::*;
    pub use super::outer::name as Tally;
}

pub use declared::main;
pub use declared::panic_case_reexported;
pub use declared::{
    EMPTY, LIMIT, Level, Named, Pair, SEEN, Same, Spoken, TITLE, Tally, WRITTEN, awaited, located,
    named, replaced, sorted,
};
pub use fixtures_dependency::planned::Planned;
pub use fixtures_dependency_base::shapes as base;
pub use fixtures_dependency_base::values::Countdown as Counting;
pub use fixtures_dependency_base::{Describe, GREETING, largest, loud, ranked};
