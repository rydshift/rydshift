//! Iterators with a destructor handed to `Sum` and `Product`, which take them by value: the
//! standard library's impls fold every item and then drop the iterator, and an impl of the
//! crate's drops it where its body lets go of it, items it never took included, called directly
//! or through a bound, and as it panics.

use std::iter::{Product, Sum};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// An iterator of the crate's that says when it is dropped, over the names it still holds.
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

impl<'a> Sum<&'a Noisy> for First {
    fn sum<I: Iterator<Item = &'a Noisy>>(iter: I) -> First {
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

fn noisy(names: &[&'static str]) -> Vec<Noisy> {
    names.iter().map(|name| Noisy(name)).collect()
}

fn lengths(names: Vec<Noisy>) -> impl Iterator<Item = usize> {
    names.into_iter().map(|noisy| noisy.0.len())
}

fn summed<S: Sum<usize>>(names: Vec<Noisy>) -> S {
    lengths(names).sum()
}

fn multiplied<P: Product<usize>>(names: Vec<Noisy>) -> P {
    lengths(names).product()
}

pub fn main() {
    let total: usize = lengths(noisy(&["ab", "cde"])).sum();
    println!("std sum {total}");
    let first: First = lengths(noisy(&["xy", "z", "uvw"])).sum();
    println!("first {}", first.0);
    let first: First = summed(noisy(&["p", "qr", "s"]));
    println!("through a bound {}", first.0);
    let total: usize = summed(noisy(&["k", "lm"]));
    println!("std through a bound {total}");
    let product: Checked = multiplied(noisy(&["ab", "cde"]));
    println!("product {}", product.0);
    let total: usize = multiplied(noisy(&["ab", "c"]));
    println!("std product {total}");
    let first: First = Names(vec!["m", "no", "pqr"])
        .map(|noisy| noisy.0.len())
        .sum();
    println!("names {}", first.0);
    let held = noisy(&["one", "two"]);
    let counted: First = held.iter().sum();
    println!("borrowed {}", counted.0);
}

pub fn panic_case_product_panics_holding_the_iterator() {
    let product: Checked = Names(vec!["ab", "", "cd"])
        .map(|noisy| noisy.0.len())
        .product();
    println!("product {}", product.0);
}
