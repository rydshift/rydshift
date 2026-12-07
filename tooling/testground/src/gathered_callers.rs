//! Covers: fixtures::gathering_callers.
//! Where a `#[track_caller]` impl of `FromIterator`, `Sum`, `Product` or `Extend` is called from:
//! the standard library's `collect`, `sum`, `product`, `partition` and `unzip`, the impls of
//! tuples, of a tuple of one field, of options and of results, and Rust's defaults of
//! `extend_one` and `extend_one_unchecked`, each at its own line; and through a bound, at the
//! program's call.

use std::iter::{FromIterator, Product, Sum};
use std::panic::Location;

/// Tracks `from_iter` and `extend`, and leaves `extend_one` and `extend_reserve` to Rust's
/// defaults.
#[derive(Default, Debug)]
struct Gathered(Vec<u8>);

impl FromIterator<u8> for Gathered {
    #[track_caller]
    fn from_iter<I: IntoIterator<Item = u8>>(items: I) -> Self {
        println!("from_iter at {}", Location::caller());
        Gathered(items.into_iter().collect())
    }
}

impl Extend<u8> for Gathered {
    #[track_caller]
    fn extend<I: IntoIterator<Item = u8>>(&mut self, items: I) {
        println!("extend at {}", Location::caller());
        self.0.extend(items);
    }
}

/// Writes its own `extend_one` and `extend_reserve`, each tracked.
#[derive(Default, Debug)]
struct OwnOne(Vec<u8>);

impl Extend<u8> for OwnOne {
    #[track_caller]
    fn extend<I: IntoIterator<Item = u8>>(&mut self, items: I) {
        println!("own extend at {}", Location::caller());
        self.0.extend(items);
    }

    #[track_caller]
    fn extend_one(&mut self, item: u8) {
        println!("own extend_one at {}", Location::caller());
        self.0.push(item);
    }

    #[track_caller]
    fn extend_reserve(&mut self, additional: usize) {
        println!("own extend_reserve at {}", Location::caller());
        self.0.reserve(additional);
    }
}

#[derive(Debug)]
struct Total(u32);

impl Sum<u8> for Total {
    #[track_caller]
    fn sum<I: Iterator<Item = u8>>(items: I) -> Self {
        println!("sum at {}", Location::caller());
        Total(items.map(u32::from).sum())
    }
}

impl Product<u8> for Total {
    #[track_caller]
    fn product<I: Iterator<Item = u8>>(items: I) -> Self {
        println!("product at {}", Location::caller());
        Total(items.map(u32::from).product())
    }
}

fn gather<C: FromIterator<u8>>() -> C {
    C::from_iter([1, 2])
}

fn grow<E: Extend<u8>>(target: &mut E) {
    target.extend([3]);
    target.extend_one(4);
    target.extend_reserve(2);
}

fn totals<S: Sum<u8> + Product<u8>>() -> (S, S) {
    (
        S::sum([1_u8, 2].into_iter()),
        S::product([3_u8, 4].into_iter()),
    )
}

pub fn main() {
    let collected: Gathered = [1_u8, 2].into_iter().collect();
    let summed: Total = [1_u8, 2].into_iter().sum();
    let multiplied: Total = [3_u8].into_iter().product();
    println!("{collected:?} {} {}", summed.0, multiplied.0);

    let bound: Gathered = gather();
    let mut defaulted = Gathered::default();
    grow(&mut defaulted);
    let mut own = OwnOne::default();
    grow(&mut own);
    let (bound_sum, bound_product): (Total, Total) = totals();
    println!("{bound:?} {defaulted:?} {own:?} {bound_sum:?} {bound_product:?}");

    let (odd, even): (Gathered, Gathered) =
        [1_u8, 2, 3].into_iter().partition(|value| value % 2 == 1);
    let (ones, others): (OwnOne, OwnOne) = [1_u8, 2].into_iter().partition(|value| *value == 1);
    println!("{odd:?} {even:?} {ones:?} {others:?}");

    // A filtered iterator is no `TrustedLen`, which an array's is, with an upper bound.
    let mut pair = (OwnOne::default(), Gathered::default());
    pair.extend([(1_u8, 2_u8)].into_iter().filter(|_| true));
    pair.extend([(3_u8, 4_u8)]);
    pair.extend_one((5, 6));
    pair.extend_reserve(1);
    let unzipped: (OwnOne, Gathered) = [(7_u8, 8_u8)].into_iter().unzip();
    println!("{pair:?} {unzipped:?}");

    let mut single = (OwnOne::default(),);
    single.extend([(9_u8,)]);
    single.extend_one((10,));
    single.extend_reserve(1);
    let collected_single: (OwnOne,) = [(11_u8,)].into_iter().collect();
    println!("{single:?} {collected_single:?}");

    let shunted: Option<Gathered> = [Some(1_u8), Some(2)].into_iter().collect();
    let shunted_sum: Option<Total> = [Some(1_u8)].into_iter().sum();
    let shunted_product: Result<Total, ()> = [Ok(2_u8)].into_iter().product();
    println!("{shunted:?} {shunted_sum:?} {shunted_product:?}");
}
