//! Covers: fixtures_islands::island_editions.
//! A dependency of edition 2015 with island functions, whose imports and absolute paths start at
//! its root: arrays given and taken by value, values with destructors in them, and `TryFrom`,
//! which that edition's prelude lacks.

use fixtures_islands_edition_dependency::{Loud, louds, name_lengths, narrowed, swapped};

pub fn main() {
    println!("{:?}", swapped(["a".to_owned(), "b".to_owned()]));
    println!("{:?}", narrowed(vec![1, u64::MAX]));
    let [first, second] = louds("one", "two");
    drop(second);
    drop(first);
    let named = [
        Loud {
            name: "x".to_owned(),
        },
        Loud {
            name: "yy".to_owned(),
        },
        Loud {
            name: "zzz".to_owned(),
        },
    ];
    println!("{} letters", name_lengths(named));
}
