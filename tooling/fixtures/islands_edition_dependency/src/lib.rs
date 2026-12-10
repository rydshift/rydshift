//! A dependency of edition 2015 with functions set aside for an island: the codec written into
//! it is compiled at its edition, whose imports and absolute paths start at the crate's root,
//! whose prelude has no `TryFrom` and whose arrays iterate by reference through the method.

use std::convert::TryFrom;

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// Says when it is dropped, by its name.
pub struct Loud {
    pub name: String,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.name);
    }
}

/// A pair of texts given back in the other order.
pub fn swapped(pair: [String; 2]) -> [String; 2] {
    set_aside!();
    let [first, second] = pair;
    [second, first]
}

/// Each number as a `usize`, or the largest one where it does not fit.
pub fn narrowed(values: Vec<u64>) -> Vec<usize> {
    set_aside!();
    values
        .iter()
        .map(|value| usize::try_from(*value).unwrap_or(usize::MAX))
        .collect()
}

/// Two values made in the island and given to the program, which drops them.
pub fn louds(first: &str, second: &str) -> [Loud; 2] {
    set_aside!();
    [
        Loud {
            name: first.to_owned(),
        },
        Loud {
            name: second.to_owned(),
        },
    ]
}

/// How long the names of three values are together; the island drops them.
pub fn name_lengths(louds: [Loud; 3]) -> usize {
    set_aside!();
    // The method iterates by reference at this edition.
    louds.iter().map(|loud| loud.name.len()).sum()
}
