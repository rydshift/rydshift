//! Covers: fixtures::from_iterator_drops, fixtures::loop_drops.
//! Iterables with destructors handed to `FromIterator` and `Extend` impls of the crate's: an
//! impl drops what it never made into an iterator where its body lets go of it, and what it made
//! and left unread as that drops, directly, through a bound, and as it panics. A `for` loop's
//! item is the body's, dropped where an iteration ends unless it moves, and what the loop
//! iterates drops once the loop ends, however it ends.

use std::iter::FromIterator;

use crate::kit::{Loud, Tick};

/// Made of nothing it is handed.
struct Ignored;

impl FromIterator<usize> for Ignored {
    fn from_iter<I: IntoIterator<Item = usize>>(_iter: I) -> Ignored {
        println!("ignoring");
        Ignored
    }
}

impl<'a> FromIterator<&'a Loud> for Ignored {
    fn from_iter<I: IntoIterator<Item = &'a Loud>>(_iter: I) -> Ignored {
        println!("ignoring borrows");
        Ignored
    }
}

impl FromIterator<Loud> for Ignored {
    fn from_iter<I: IntoIterator<Item = Loud>>(_iter: I) -> Ignored {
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

struct Shelf(Vec<Loud>);

impl IntoIterator for Shelf {
    type Item = Loud;
    type IntoIter = std::vec::IntoIter<Loud>;

    fn into_iter(self) -> std::vec::IntoIter<Loud> {
        println!("shelf into_iter");
        self.0.into_iter()
    }
}

struct Countdown(usize);

impl Iterator for Countdown {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop countdown at {}", self.0);
    }
}

/// A collection of the crate's whose iterator is one of the crate's with a destructor.
struct Stack(usize);

impl IntoIterator for Stack {
    type Item = usize;
    type IntoIter = Countdown;

    fn into_iter(self) -> Countdown {
        println!("stack into_iter");
        Countdown(self.0)
    }
}

fn extended<E: Extend<usize>>(target: &mut E, from: Stack) {
    target.extend(from);
}

fn louds(names: &[&'static str]) -> Vec<Loud> {
    names.iter().map(|name| Loud(name)).collect()
}

fn lengths(names: Vec<Loud>) -> impl Iterator<Item = usize> {
    names.into_iter().map(|loud| loud.0.len())
}

fn gathered<C: FromIterator<usize>>(names: Vec<Loud>) -> C {
    lengths(names).collect()
}

fn collections() {
    let _ignored: Ignored = lengths(louds(&["a", "bc"])).collect();
    let head: Head = lengths(louds(&["de", "f", "ghi"])).collect();
    println!("head {}", head.0);
    let _ignored: Ignored = gathered(louds(&["j", "kl"]));
    let head: Head = gathered(louds(&["mno", "p"]));
    let total: Vec<usize> = gathered(louds(&["q", "rs"]));
    println!("through a bound {} {total:?}", head.0);
    let _ignored = Ignored::from_iter(louds(&["t", "uv"]));
    let _ignored = Ignored::from_iter(Shelf(louds(&["w", "xy"])));
    let held = louds(&["z"]);
    let _ignored: Ignored = held.iter().collect();
    let mut deaf = Deaf(0);
    deaf.extend(lengths(louds(&["aa", "b"])));
    let head: Head = Countdown(3).collect();
    let _ignored: Ignored = Countdown(2).collect();
    let stacked = Head::from_iter(Stack(4));
    let _ignored = Ignored::from_iter(Stack(2));
    deaf.extend(Countdown(2));
    extended(&mut deaf, Stack(1));
    println!("heads {} {} deaf {}", head.0, stacked.0, deaf.0);
}

fn first_over(values: Vec<Tick>, limit: u8) -> Option<u8> {
    for value in values {
        if value.0 > limit {
            return Some(value.0);
        }
        println!("seen {}", value.0);
    }
    None
}

fn keep_odd(values: Vec<Tick>) -> Vec<Tick> {
    let mut kept = Vec::new();
    for value in values {
        if value.0 % 2 == 1 {
            kept.push(value);
            continue;
        }
        println!("skip {}", value.0);
    }
    kept
}

fn loops() {
    for value in crate::kit::ticks(0..3) {
        println!("body {}", value.0);
    }
    println!("found {:?}", first_over(crate::kit::ticks(20..24), 21));
    let kept = keep_odd(crate::kit::ticks(30..34));
    println!("kept {}", kept.len());
    drop(kept);
    for value in [Tick(40), Tick(41)] {
        println!("body {}", value.0);
    }
    let mut iterator = crate::kit::ticks(60..64).into_iter();
    for value in &mut iterator {
        if value.0 == 61 {
            break;
        }
    }
    println!("left {}", iterator.len());
    drop(iterator);
    'outer: for outer in crate::kit::ticks(70..72) {
        for inner in crate::kit::ticks(80..83) {
            if inner.0 == 81 {
                continue 'outer;
            }
            println!("pair {} {}", outer.0, inner.0);
        }
    }
}

pub fn main() {
    collections();
    loops();
    println!("end");
}

pub fn panic_case_from_iter_holding_countdown() {
    let checked: Checked = Countdown(3).collect();
    println!("{}", checked.0);
}

pub fn panic_case_from_iter_holding_iterator() {
    let checked: Checked = lengths(louds(&["ab", "", "cd"])).collect();
    println!("{}", checked.0);
}

pub fn panic_case_loop_body() {
    for value in crate::kit::ticks(90..94) {
        if value.0 == 91 {
            panic!("stopped at {}", value.0);
        }
        println!("body {}", value.0);
    }
}
