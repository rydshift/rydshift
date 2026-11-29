//! A trait's method that sorts what its own type parameters build: its default sorts keys of its
//! own `K` and pairs of them with values, an impl that overrides it sorts other pairs, and each is
//! called on a concrete type, through a bound, and from generic code that is itself handed `K`.
//! Each key says when it is compared, so the sort Rust picks by the layout of what it
//! sorts shows in the order of the comparisons.

use std::cmp::Ordering;
use std::fmt::Debug;

/// A key that says when it is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Logged(u32);

impl PartialOrd for Logged {
    fn partial_cmp(&self, other: &Logged) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Logged {
    fn cmp(&self, other: &Logged) -> Ordering {
        print!("{}-{} ", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

pub trait Ranking {
    fn values(&self) -> Vec<u32>;

    /// The values' keys sorted, then the pairs of key and value sorted.
    fn ranked<K: Ord + Copy + Debug, F: Fn(u32) -> K>(&self, key: F) -> Vec<(K, u32)> {
        let mut keys: Vec<K> = self.values().into_iter().map(&key).collect();
        keys.sort();
        println!();
        println!("keys {keys:?}");
        let mut pairs: Vec<(K, u32)> = self
            .values()
            .into_iter()
            .map(|value| (key(value), value))
            .collect();
        pairs.sort_unstable();
        println!();
        pairs
    }
}

struct Plain(Vec<u32>);

impl Ranking for Plain {
    fn values(&self) -> Vec<u32> {
        self.0.clone()
    }
}

/// Sorts the pairs the other way round, descending, and the keys of three of them.
struct Overriding(Vec<u32>);

impl Ranking for Overriding {
    fn values(&self) -> Vec<u32> {
        self.0.clone()
    }

    #[expect(
        clippy::unnecessary_sort_by,
        reason = "the fixture sorts by a comparator so the override needs a layout the default does not"
    )]
    fn ranked<K: Ord + Copy + Debug, F: Fn(u32) -> K>(&self, key: F) -> Vec<(K, u32)> {
        let mut flipped: Vec<(u32, K)> = self
            .values()
            .into_iter()
            .map(|value| (value, key(value)))
            .collect();
        flipped.sort_by(|left, right| right.1.cmp(&left.1));
        println!();
        let mut triples: Vec<[K; 3]> = flipped.iter().map(|(_, key)| [*key; 3]).collect();
        triples.sort();
        println!();
        flipped
            .into_iter()
            .map(|(value, key)| (key, value))
            .collect()
    }
}

fn through_bound<R: Ranking>(ranking: &R) -> Vec<(Logged, u32)> {
    ranking.ranked(|value| Logged(value % 7))
}

fn handed_on<R: Ranking, K: Ord + Copy + Debug>(
    ranking: &R,
    key: impl Fn(u32) -> K,
) -> Vec<(K, u32)> {
    ranking.ranked(key)
}

fn by_six(value: u32) -> Logged {
    Logged(value % 6)
}

fn values() -> Vec<u32> {
    vec![
        17, 3, 25, 8, 11, 30, 2, 19, 6, 14, 27, 1, 22, 9, 16, 4, 28, 12, 20, 5,
    ]
}

pub fn main() {
    let plain = Plain(values());
    println!("concrete {:?}", plain.ranked(|value| Logged(value % 5)));
    println!("bound {:?}", through_bound(&plain));
    println!(
        "handed {:?}",
        handed_on(&plain, |value| (Logged(value % 3), value as u8))
    );
    let overriding = Overriding(values());
    println!(
        "overriding {:?}",
        overriding.ranked(|value| Logged(value % 4))
    );
    println!("overriding bound {:?}", through_bound(&overriding));
    #[expect(
        clippy::type_complexity,
        reason = "the fixture names the method as a value at a function pointer's type"
    )]
    let taken: fn(&Plain, fn(u32) -> Logged) -> Vec<(Logged, u32)> = Plain::ranked;
    println!("taken {:?}", taken(&plain, by_six));
    println!(
        "overriding handed {:?}",
        handed_on(&overriding, |value| Logged(value / 3))
    );
}
