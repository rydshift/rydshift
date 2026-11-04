//! `sum` and `product` into the standard library's impls that wrap another: an option or a
//! result of a type of the crate's, which its own `Sum` or `Product` makes, of numbers nested in
//! options and results, and of durations, called directly and through a bound. A `None` or an
//! `Err` ends the sum: what the iterator still holds is dropped with it, and the total made so
//! far is dropped before the `None` or the `Err` is given back.

use std::iter::{Product, Sum};
use std::time::Duration;

/// An amount that says when it is dropped.
#[derive(Debug)]
struct Money(i64);

impl Drop for Money {
    fn drop(&mut self) {
        println!("drop money {}", self.0);
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        println!("summing money");
        Money(iter.map(|money| money.0).sum())
    }
}

impl<'a> Sum<&'a Money> for Money {
    fn sum<I: Iterator<Item = &'a Money>>(iter: I) -> Money {
        println!("summing borrowed money");
        Money(iter.map(|money| money.0).sum())
    }
}

impl Product for Money {
    fn product<I: Iterator<Item = Money>>(iter: I) -> Money {
        println!("multiplying money");
        Money(iter.map(|money| money.0).product())
    }
}

/// A name that says when it is dropped.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn noisy(names: &[&'static str]) -> Vec<Noisy> {
    names.iter().map(|name| Noisy(name)).collect()
}

fn summed<T: Sum<T>>(values: Vec<Option<T>>) -> Option<T> {
    values.into_iter().sum()
}

pub fn main() {
    let some: Option<Money> = vec![Some(Money(1)), Some(Money(2))].into_iter().sum();
    println!("some {some:?}");
    drop(some);
    let none: Option<Money> = vec![Some(Money(3)), None, Some(Money(4))].into_iter().sum();
    println!("none {none:?}");
    let failed: Result<Money, String> = vec![Ok(Money(5)), Err("short".to_string()), Ok(Money(6))]
        .into_iter()
        .sum();
    println!("failed {failed:?}");
    drop(failed);
    let product: Option<Money> = vec![Some(Money(2)), Some(Money(7))].into_iter().product();
    println!("product {product:?}");
    drop(product);
    let held = [Money(8), Money(9)];
    let borrowed: Option<Money> = held.iter().map(Some).sum();
    println!("borrowed {borrowed:?}");
    drop(borrowed);
    drop(held);

    let nested: Option<Option<i32>> = [Some(Some(1)), Some(None), Some(Some(2))].into_iter().sum();
    println!("nested {nested:?}");
    let outer: Option<Option<i32>> = [Some(Some(1)), None].into_iter().sum();
    println!("outer {outer:?}");
    let mixed: Result<Option<u8>, String> = vec![Ok(Some(200)), Ok(Some(50))].into_iter().sum();
    println!("mixed {mixed:?}");
    let durations: Option<Option<Duration>> = [
        Some(Some(Duration::from_millis(1500))),
        Some(Some(Duration::from_millis(700))),
    ]
    .into_iter()
    .sum();
    println!("durations {durations:?}");

    let lengths: Option<usize> = noisy(&["ab", "", "cde"])
        .into_iter()
        .map(|name| (!name.0.is_empty()).then_some(name.0.len()))
        .sum();
    println!("lengths {lengths:?}");
    let total: usize = noisy(&["f", "gh"])
        .into_iter()
        .map(|name| name.0.len())
        .sum();
    println!("total {total}");

    println!("bound {:?}", summed(vec![Some(Money(10)), Some(Money(11))]));
    println!("bound none {:?}", summed(vec![Some(Money(12)), None]));
    println!(
        "bound numbers {:?}",
        summed(vec![Some(1.5_f64), Some(2.25)])
    );
}

pub fn panic_case_overflow_drops_what_the_iterator_holds() {
    let total: Option<u8> = noisy(&["x", "y", "z"])
        .into_iter()
        .map(|name| Some(if name.0 == "y" { 250 } else { 10 }))
        .sum();
    println!("unreached {total:?}");
}
