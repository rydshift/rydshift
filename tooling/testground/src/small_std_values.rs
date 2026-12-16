//! Covers: fixtures::std_small_values.
//! The standard library's small values: why text was no integer, as `ParseIntError::kind` gives
//! it, matched, copied, compared and hashed; a `Layout` made of a size and an alignment, at the
//! edges of what makes one, and the `LayoutError` of what does not; and the `Debug` of the
//! standard streams and their locks.

use std::alloc::{Layout, LayoutError};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io;
use std::num::{IntErrorKind, NonZeroU8, ParseIntError};
use std::str::FromStr;

fn hashed<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn describe(kind: &IntErrorKind) -> &'static str {
    match kind {
        IntErrorKind::Empty => "empty",
        IntErrorKind::InvalidDigit => "invalid digit",
        IntErrorKind::PosOverflow => "too large",
        IntErrorKind::NegOverflow => "too small",
        IntErrorKind::Zero => "zero",
        _ => "other",
    }
}

fn kind_of<T: FromStr<Err = ParseIntError>>(text: &str) -> Option<IntErrorKind> {
    text.parse::<T>().err().map(|error| *error.kind())
}

#[expect(
    clippy::clone_on_copy,
    reason = "the fixture holds IntErrorKind's Clone"
)]
fn kinds() {
    for text in ["", "12a", "300", "-300", "-", "+", "77"] {
        match text.parse::<i8>() {
            Ok(value) => println!("{text:?} parsed {value}"),
            Err(error) => {
                let kind = error.kind();
                println!("{text:?} {kind:?} {} {}", describe(kind), hashed(kind));
            }
        }
    }
    println!("non-zero {:?}", kind_of::<NonZeroU8>("0"));
    println!("unsigned {:?}", kind_of::<u32>("-1"));
    if let Some(copied) = kind_of::<u32>("x") {
        let cloned = copied.clone();
        println!(
            "{cloned:?} {} {}",
            copied == IntErrorKind::InvalidDigit,
            copied != IntErrorKind::Empty
        );
    }
    println!(
        "same hash {}",
        kind_of::<u8>("999").map(|kind| hashed(&kind)) == Some(hashed(&IntErrorKind::PosOverflow))
    );
    println!("{:#?}", kind_of::<u16>(""));
}

fn layouts() {
    let sizes: [(usize, usize); 10] = [
        (8, 8),
        (0, 1),
        (3, 4),
        (16, 3),
        (8, 0),
        (18_446_744_073_709_551_615, 1),
        (9_223_372_036_854_775_807, 1),
        (9_223_372_036_854_775_800, 8),
        (9_223_372_036_854_775_801, 8),
        (1, 9_223_372_036_854_775_808),
    ];
    for (size, align) in sizes {
        match Layout::from_size_align(size, align) {
            Ok(layout) => println!(
                "{size} {align}: {layout:?} {} {}",
                layout.size(),
                layout.align()
            ),
            Err(error) => println!("{size} {align}: {error:?} {error}"),
        }
    }
    println!("{:?}", Layout::from_size_align(4, 5));
    println!("{:?}", Layout::from_size_align(4, 4));
    if let Ok(made) = Layout::from_size_align(4, 4) {
        let laid = Layout::new::<u32>();
        println!("{} {}", made == laid, hashed(&made) == hashed(&laid));
        println!("{}", made == Layout::new::<u64>());
    }
    let errors: Vec<LayoutError> = [(1, 3), (2, 0)]
        .into_iter()
        .filter_map(|(size, align)| Layout::from_size_align(size, align).err())
        .collect();
    if let [first, second] = errors.as_slice() {
        let cloned = first.clone();
        println!("{} {cloned:?} {:>50}|", first == second, cloned);
    }
}

fn streams() {
    let stdout = io::stdout();
    let stderr = io::stderr();
    println!("{stdout:?} {stderr:?}");
    let locked = format!("{:?} {:?}", stdout.lock(), stderr.lock());
    println!("{locked}");
    println!("{:#?}", io::stdout());
}

pub fn main() {
    kinds();
    layouts();
    streams();
}
