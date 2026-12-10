//! Types with no need of their own whose values stay in the island because a function that
//! needs it cannot otherwise be an island function. A method of a trait's impl for the type,
//! which translated code reaches through the trait by no name a caller could be set aside for;
//! a function lent a value with a destructor, which a copy made to cross would drop twice; and
//! one that gives a reference to a value that borrows text for the whole run. What reads or
//! builds such a type's fields then runs in the island too, and each function is an island
//! function that takes or gives the value by its handle. A method of an impl a macro writes,
//! whose header no source names, is an island function that names the impl by the types rustc
//! gives it. A derived `Eq` of a type the island keeps writes a method nothing calls and only
//! the derive can name, which is no island function. A pointer to a value the island keeps is
//! compared, ordered, erased and hashed by the island's address of it.

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::AddAssign;
use std::rc::Rc;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// Shares its entries, which no export can lend as bytes.
pub struct Ledger {
    entries: Rc<RefCell<Vec<u32>>>,
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger {
            entries: Rc::default(),
        }
    }

    pub fn total(&self) -> u32 {
        self.entries.borrow().iter().sum()
    }

    /// Another ledger that shares these entries.
    pub fn shared(&self) -> Ledger {
        Ledger {
            entries: Rc::clone(&self.entries),
        }
    }
}

impl Default for Ledger {
    fn default() -> Ledger {
        Ledger::new()
    }
}

impl AddAssign<u32> for Ledger {
    fn add_assign(&mut self, value: u32) {
        set_aside!();
        self.entries.borrow_mut().push(value);
    }
}

/// Says when it is dropped, which a copy made to cross would say again.
pub struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

pub fn noisy(name: &str) -> Noisy {
    Noisy {
        name: name.to_owned(),
    }
}

/// Lent a value with a destructor, which keeps the type's values in the island.
pub fn loudness(noisy: &Noisy) -> usize {
    set_aside!();
    noisy.name.len()
}

/// A label the program holds for its whole run, which borrows text for as long.
pub struct Label {
    name: &'static str,
    rank: u8,
}

static LABELS: [Label; 2] = [
    Label {
        name: "first",
        rank: 1,
    },
    Label {
        name: "second",
        rank: 2,
    },
];

/// Gives a reference to a value that borrows for the whole run, which keeps the type's values
/// in the island and lends the program the one the island holds.
pub fn label(second: bool) -> &'static Label {
    set_aside!();
    if second { &LABELS[1] } else { &LABELS[0] }
}

/// What a hasher makes of a pointer, which Rust hashes by its address.
fn hashed(pointer: *const Label) -> u64 {
    let mut hasher = DefaultHasher::new();
    pointer.hash(&mut hasher);
    hasher.finish()
}

pub fn name(label: &Label) -> &'static str {
    label.name
}

pub fn rank(label: &Label) -> u8 {
    label.rank
}

/// Scales a number by a factor of its own.
pub trait Scaled {
    fn scaled(&self, by: u32) -> u32;
}

/// Writes an impl of `Scaled` whose header is the macro's, which no source names it by.
macro_rules! scaled_by {
    ($name:ident, $factor:literal) => {
        pub struct $name(pub u32);

        impl Scaled for $name {
            fn scaled(&self, by: u32) -> u32 {
                set_aside!();
                self.0 * by * $factor
            }
        }
    };
}

scaled_by!(Doubled, 2);
scaled_by!(Tripled, 3);

/// A place in a text, by a raw pointer, which keeps its values in the island, with its derived
/// equality.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Place {
    at: *const u8,
    line: u32,
}

static TEXT: &str = "one\ntwo";

pub fn place(line: u32) -> Place {
    Place {
        at: TEXT.as_ptr(),
        line,
    }
}

pub fn line(place: Place) -> u32 {
    place.line
}

/// Compares through `Eq`, as generic code does.
fn same<T: Eq>(left: &T, right: &T) -> bool {
    left == right
}

/// Scales through the trait, as generic code does.
fn scaled_generically<T: Scaled>(value: &T) -> u32 {
    value.scaled(10)
}

/// Adds through the trait, as generic code does.
fn added<T: AddAssign<u32>>(target: &mut T, value: u32) {
    *target += value;
}

pub fn main() {
    let mut ledger = Ledger::default();
    ledger += 3;
    added(&mut ledger, 4);
    let mut other = ledger.shared();
    other += 5;
    println!("{} {}", ledger.total(), other.total());
    let first = noisy("first");
    {
        let second = noisy("second");
        println!("{} {}", loudness(&first), loudness(&second));
    }
    println!("{} kept", loudness(&first));
    let (one, two) = (label(false), label(true));
    println!(
        "{} {} {} {} {}",
        name(one),
        rank(one),
        name(two),
        rank(two),
        std::ptr::eq(one, label(false))
    );
    let (kept, again, later) = (
        one as *const Label,
        label(false) as *const Label,
        two as *const Label,
    );
    println!(
        "{} {} {} {}",
        kept == again,
        kept < later,
        kept.cast::<()>() == again.cast::<()>(),
        hashed(kept) == hashed(again)
    );
    let (doubled, tripled) = (Doubled(4), Tripled(5));
    println!(
        "{} {} {}",
        doubled.scaled(1),
        tripled.scaled(2),
        scaled_generically(&doubled)
    );
    let (first, again, second) = (place(1), place(1), place(2));
    println!(
        "{} {} {} {}",
        first == again,
        first != second,
        same(&first, &second),
        line(second)
    );
}
