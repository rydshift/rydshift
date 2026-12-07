//! Island functions of a dependency of edition 2015, whose codec is compiled at that edition, where
//! imports and absolute paths start at the crate's root: arrays given and taken by value, values
//! with destructors among them dropped where Rust drops them, and numbers narrowed with `TryFrom`,
//! which that edition's prelude lacks.

use fixtures_islands_edition_dependency::{Loud, louds, name_lengths, narrowed, swapped};

pub fn main() {
    println!("{:?}", swapped(["left".to_owned(), "right".to_owned()]));
    println!("{:?}", narrowed(vec![0, 7, u64::MAX]));
    let [first, second] = louds("first", "second");
    println!("given {} and {}", first.name, second.name);
    drop(second);
    println!("dropped the second first");
    drop(first);
    let named = [
        Loud {
            name: "a".to_owned(),
        },
        Loud {
            name: "bb".to_owned(),
        },
        Loud {
            name: "ccc".to_owned(),
        },
    ];
    println!("{} letters", name_lengths(named));
}
