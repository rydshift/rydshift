//! Iterables with a destructor handed to `FromIterator` and `Extend` impls of the crate's, which
//! take them by value: an impl drops what it never made into an iterator where its body lets go
//! of it, and what it made and left unread as that drops, called directly or through a bound,
//! and as it panics.

use std::iter::FromIterator;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Made of nothing it is handed.
struct Ignored;

impl FromIterator<usize> for Ignored {
    fn from_iter<I: IntoIterator<Item = usize>>(_iter: I) -> Ignored {
        println!("ignoring");
        Ignored
    }
}

impl<'a> FromIterator<&'a Noisy> for Ignored {
    fn from_iter<I: IntoIterator<Item = &'a Noisy>>(_iter: I) -> Ignored {
        println!("ignoring borrows");
        Ignored
    }
}

impl FromIterator<Noisy> for Ignored {
    fn from_iter<I: IntoIterator<Item = Noisy>>(_iter: I) -> Ignored {
        println!("ignoring names");
        Ignored
    }
}

/// Made of the first item, the iterator it made dropped with the rest unread.
struct Head(usize);

impl FromIterator<usize> for Head {
    fn from_iter<I: IntoIterator<Item = usize>>(iter: I) -> Head {
        let mut made = iter.into_iter();
        Head(made.next().unwrap_or(0))
    }
}

/// Panics on an item of zero, holding the iterator it made.
struct Checked(usize);

impl FromIterator<usize> for Checked {
    fn from_iter<I: IntoIterator<Item = usize>>(iter: I) -> Checked {
        let mut total = 0;
        for item in iter {
            if item == 0 {
                panic!("a zero");
            }
            total += item;
        }
        Checked(total)
    }
}

/// Takes in nothing it is handed.
struct Deaf(usize);

impl Extend<usize> for Deaf {
    fn extend<I: IntoIterator<Item = usize>>(&mut self, _iter: I) {
        self.0 += 1;
    }
}

/// A collection of the crate's, whose `IntoIterator` makes an iterator of its names.
struct Shelf(Vec<Noisy>);

impl IntoIterator for Shelf {
    type Item = Noisy;
    type IntoIter = std::vec::IntoIter<Noisy>;

    fn into_iter(self) -> std::vec::IntoIter<Noisy> {
        println!("shelf into_iter");
        self.0.into_iter()
    }
}

fn noisy(names: &[&'static str]) -> Vec<Noisy> {
    names.iter().map(|name| Noisy(name)).collect()
}

fn lengths(names: Vec<Noisy>) -> impl Iterator<Item = usize> {
    names.into_iter().map(|noisy| noisy.0.len())
}

fn gathered<C: FromIterator<usize>>(names: Vec<Noisy>) -> C {
    lengths(names).collect()
}

pub fn main() {
    let _ignored: Ignored = lengths(noisy(&["a", "bc"])).collect();
    println!("after ignored");
    let head: Head = lengths(noisy(&["de", "f", "ghi"])).collect();
    println!("head {}", head.0);
    let _ignored: Ignored = gathered(noisy(&["j", "kl"]));
    println!("after ignored through a bound");
    let head: Head = gathered(noisy(&["mno", "p"]));
    println!("head through a bound {}", head.0);
    let total: Vec<usize> = gathered(noisy(&["q", "rs"]));
    println!("std through a bound {total:?}");
    let _ignored = Ignored::from_iter(noisy(&["t", "uv"]));
    println!("after ignored vector");
    let _ignored = Ignored::from_iter(Shelf(noisy(&["w", "xy"])));
    println!("after ignored shelf");
    let held = noisy(&["z"]);
    let _ignored: Ignored = held.iter().collect();
    println!("after ignored borrows");
    let mut deaf = Deaf(0);
    deaf.extend(lengths(noisy(&["aa", "b"])));
    println!("deaf {}", deaf.0);
}

pub fn panic_case_from_iter_panics_holding_the_iterator() {
    let checked: Checked = lengths(noisy(&["ab", "", "cd"])).collect();
    println!("{}", checked.0);
}
