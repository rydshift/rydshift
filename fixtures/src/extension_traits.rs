//! Traits that extend iterators, as `itertools` does: defaults over what `Self: Iterator`
//! gives, one that chains the first item back onto the rest, a blanket impl for every iterator
//! and one for an iterator of the crate's, an impl generic over an iterator whose items it does
//! not fix, and generic code over an associated type whose bound fixes them. Each item says when
//! it is dropped, so every item a default passes over or lets go of is dropped where Rust drops
//! it.

use std::fmt::Display;

/// A value that says when it is dropped.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Display for Noisy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// What an iterator gains, as `Itertools` does.
pub trait Extra: Iterator {
    /// The greatest item, as the last of those that compare equal: each other one is dropped.
    fn largest_item(self) -> Option<Self::Item>
    where
        Self: Sized,
        Self::Item: PartialOrd,
    {
        largest(self)
    }

    /// The item at `index`, each before it dropped.
    fn item_at(mut self, index: usize) -> Option<Self::Item>
    where
        Self: Sized,
    {
        self.nth(index)
    }

    /// The sum of the items, as `itertools`'s `sum1`: the first is chained back onto the rest.
    fn sum1<S>(mut self) -> Option<S>
    where
        Self: Sized,
        S: std::iter::Sum<Self::Item>,
    {
        self.next()
            .map(|first| std::iter::once(first).chain(self).sum())
    }

    /// The items written one after another, each dropped once written.
    fn joined(self, separator: &str) -> String
    where
        Self: Sized,
        Self::Item: Display,
    {
        let mut text = String::new();
        for (index, item) in self.enumerate() {
            if index > 0 {
                text.push_str(separator);
            }
            text.push_str(&item.to_string());
        }
        text
    }
}

impl<I: Iterator> Extra for I {}

fn largest<I: IntoIterator>(iterable: I) -> Option<I::Item>
where
    I::Item: PartialOrd,
{
    let mut best: Option<I::Item> = None;
    for item in iterable {
        best = match best {
            Some(current) if current > item => Some(current),
            _ => Some(item),
        };
    }
    best
}

impl PartialEq for Noisy {
    fn eq(&self, other: &Noisy) -> bool {
        self.0 == other.0
    }
}

impl PartialOrd for Noisy {
    fn partial_cmp(&self, other: &Noisy) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.0)
    }
}

/// An iterator of the crate's over names, with its own `Extra`.
struct Names(Vec<&'static str>);

impl Iterator for Names {
    type Item = Noisy;

    fn next(&mut self) -> Option<Noisy> {
        if self.0.is_empty() {
            None
        } else {
            Some(Noisy(self.0.remove(0)))
        }
    }
}

/// Picks an item of an iterator it is handed, whose items it does not fix.
pub trait Picking<I> {
    fn pick(self, iterator: I) -> Option<String>;
}

impl<I: Iterator> Picking<I> for usize
where
    I::Item: Display,
{
    fn pick(self, mut iterator: I) -> Option<String> {
        iterator.nth(self).map(|item| item.to_string())
    }
}

/// What hands out the bytes it holds.
pub trait Source {
    type Bytes<'s>: Iterator<Item = u8>
    where
        Self: 's;

    fn bytes(&self) -> Self::Bytes<'_>;
}

struct Held(Vec<u8>);

impl Source for Held {
    type Bytes<'s> = std::iter::Copied<std::slice::Iter<'s, u8>>;

    fn bytes(&self) -> Self::Bytes<'_> {
        self.0.iter().copied()
    }
}

fn total<S: Source>(source: &S) -> u32 {
    source.bytes().map(u32::from).sum()
}

fn noisy(names: &[&'static str]) -> std::vec::IntoIter<Noisy> {
    names
        .iter()
        .map(|name| Noisy(name))
        .collect::<Vec<_>>()
        .into_iter()
}

pub fn main() {
    println!("{:?}", [3_u8, 9, 4].into_iter().largest_item());
    let largest = noisy(&["b", "d", "a"]).largest_item();
    println!("largest {}", largest.as_ref().map_or("none", |item| item.0));
    drop(largest);
    let at = noisy(&["x", "y", "z"]).item_at(1);
    println!("at {}", at.as_ref().map_or("none", |item| item.0));
    drop(at);
    println!("{}", noisy(&["p", "q"]).joined(", "));
    println!("{:?}", [3_u32, 9, 4].into_iter().sum1::<u32>());
    println!("{:?}", std::iter::empty::<u32>().sum1::<u32>());
    println!(
        "{:?}",
        Names(vec!["s", "t"])
            .map(|item| item.0.len())
            .sum1::<usize>()
    );
    let own = Names(vec!["m", "n", "o"]).item_at(2);
    println!("own {}", own.as_ref().map_or("none", |item| item.0));
    drop(own);
    println!("{}", Names(vec!["k", "j"]).joined("+"));
    println!("{:?}", 1_usize.pick(noisy(&["first", "second", "third"])));
    println!("{}", total(&Held(vec![1, 2, 3, 250])));
}
