//! Covers: fixtures::sum_drops, fixtures::option_closure_drops,
//! fixtures::trait_default_parameter_drop.
//! What takes its argument by value drops it where it lets go: `Sum` and `Product` impls of the
//! standard library and of the crate's, the items an impl never took included, through a bound
//! and as it panics; closures handed to `Option`, `Result` and `bool` methods, called (dropped
//! as the call ends), left uncalled (dropped as the method returns) or panicking; a trait
//! default dropping a value of the trait's parameter.

use std::iter::{Product, Sum};

use crate::kit::{Loud, owning};

/// An iterator of the crate's that says when it is dropped, over the names it still holds.
struct Names(Vec<&'static str>);

impl Iterator for Names {
    type Item = Loud;

    fn next(&mut self) -> Option<Loud> {
        if self.0.is_empty() {
            None
        } else {
            Some(Loud(self.0.remove(0)))
        }
    }
}

impl Drop for Names {
    fn drop(&mut self) {
        println!("drop names, {} left", self.0.len());
    }
}

/// A sum that takes the first item and lets the rest of the iterator go.
struct First(usize);

impl Sum<usize> for First {
    fn sum<I: Iterator<Item = usize>>(mut iter: I) -> First {
        let first = iter.next().unwrap_or(0);
        println!("took {first}");
        First(first)
    }
}

impl<'a> Sum<&'a Loud> for First {
    fn sum<I: Iterator<Item = &'a Loud>>(iter: I) -> First {
        First(iter.count())
    }
}

/// A product that panics on an item of zero, as it holds the iterator.
struct Checked(usize);

impl Product<usize> for Checked {
    fn product<I: Iterator<Item = usize>>(iter: I) -> Checked {
        let mut total = 1;
        for item in iter {
            if item == 0 {
                panic!("a zero");
            }
            total *= item;
        }
        Checked(total)
    }
}

fn louds(names: &[&'static str]) -> Vec<Loud> {
    names.iter().map(|name| Loud(name)).collect()
}

fn lengths(names: Vec<Loud>) -> impl Iterator<Item = usize> {
    names.into_iter().map(|loud| loud.0.len())
}

fn summed<S: Sum<usize>>(names: Vec<Loud>) -> S {
    lengths(names).sum()
}

fn multiplied<P: Product<usize>>(names: Vec<Loud>) -> P {
    lengths(names).product()
}

fn sums() {
    let total: usize = lengths(louds(&["ab", "cde"])).sum();
    let first: First = lengths(louds(&["xy", "z", "uvw"])).sum();
    let bound: First = summed(louds(&["p", "qr", "s"]));
    let std_bound: usize = summed(louds(&["k", "lm"]));
    println!("sums {total} {} {} {std_bound}", first.0, bound.0);
    let product: Checked = multiplied(louds(&["ab", "cde"]));
    let std_product: usize = multiplied(louds(&["ab", "c"]));
    let names: First = Names(vec!["m", "no", "pqr"]).map(|loud| loud.0.len()).sum();
    let held = louds(&["one", "two"]);
    let counted: First = held.iter().sum();
    println!(
        "products {} {std_product} {} {}",
        product.0, names.0, counted.0
    );
}

/// Keeps what it is handed, so a closure that moves its capture into it drops nothing itself.
fn kept(loud: Loud, value: u32) -> u32 {
    println!("kept {}", loud.0);
    value + 1
}

fn some(value: u32) -> Option<u32> {
    Some(value)
}

fn none() -> Option<u32> {
    None
}

fn ok(value: u32) -> Result<u32, &'static str> {
    Ok(value)
}

fn err(error: &'static str) -> Result<u32, &'static str> {
    Err(error)
}

#[expect(
    clippy::bind_instead_of_map,
    reason = "`and_then`'s closure moves what it owns into what it gives"
)]
fn closures() {
    println!(
        "{:?} {:?}",
        some(1).map(owning!("map called", |value| value + 1)),
        none().map(owning!("map uncalled", |value| value + 1))
    );
    let held = Loud("and_then moved");
    println!(
        "{:?}",
        some(2).and_then(move |value| Some(kept(held, value)))
    );
    println!(
        "{:?} {:?}",
        none().or_else(owning!("or_else called", || Some(0))),
        some(3).or_else(owning!("or_else uncalled", || Some(0)))
    );
    println!(
        "{:?}",
        some(4).filter(owning!("filter", |value| *value > 1))
    );
    println!(
        "{} {}",
        none().unwrap_or_else(owning!("unwrap_or_else called", || 0)),
        some(5).unwrap_or_else(owning!("unwrap_or_else uncalled", || 0))
    );
    println!("{:?}", none().ok_or_else(owning!("ok_or_else", || 1)));
    println!(
        "{}",
        some(6).map_or(0, owning!("map_or", |value| value + 1))
    );
    println!(
        "{} {}",
        some(7).is_some_and(owning!("is_some_and", |value| value > 1)),
        none().is_none_or(owning!("is_none_or", |value| value > 1))
    );
    let mut slot: Option<u32> = None;
    println!(
        "{}",
        slot.get_or_insert_with(owning!("get_or_insert_with", || 0))
    );
    let mut slot = Some(8_u32);
    println!("{:?}", slot.take_if(owning!("take_if", |value| *value > 1)));
    println!(
        "{}",
        some(9).map_or_else(
            owning!("default uncalled", || 0),
            owning!("mapped called", |value| value + 1)
        )
    );
    println!(
        "{}",
        none().map_or_else(
            owning!("default called", || 0),
            owning!("mapped uncalled", |value| value + 1)
        )
    );
    println!(
        "{:?} {:?}",
        ok(1).map(owning!("result map", |value| value + 1)),
        err("e").map(owning!("result map uncalled", |value| value + 1))
    );
    println!(
        "{:?}",
        err("e").map_err(owning!("map_err", |error| error.len()))
    );
    let held = Loud("result and_then moved");
    println!(
        "{:?}",
        ok(2).and_then(move |value| Ok::<u32, &str>(kept(held, value)))
    );
    println!(
        "{:?}",
        err("e").or_else(owning!("result or_else", |_error| Ok::<u32, &str>(0)))
    );
    println!(
        "{:?} {:?}",
        true.then(owning!("then", || 1)),
        false.then(owning!("then uncalled", || 1))
    );
}

trait Consume<Value> {
    fn consume(value: Value) {
        drop(value);
    }
}

impl Consume<Loud> for () {}

pub fn main() {
    sums();
    closures();
    <() as Consume<Loud>>::consume(Loud("parameter"));
    println!("done");
}

pub fn panic_case_product_holding_iterator() {
    let product: Checked = Names(vec!["ab", "", "cd"])
        .map(|loud| loud.0.len())
        .product();
    println!("product {}", product.0);
}

pub fn panic_case_map_closure() {
    let _ = some(1).map(owning!("panicking map", |value| {
        if value > 0 {
            panic!("map panics");
        }
        value
    }));
}

pub fn panic_case_uncalled_closure_then_panic() {
    let _ = some(1).map_or_else(
        owning!("left uncalled", || 0),
        owning!("panics", |value| {
            if value > 0 {
                panic!("mapped panics");
            }
            value
        }),
    );
}
