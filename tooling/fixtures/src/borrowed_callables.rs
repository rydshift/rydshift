//! A `&mut` of a closure, of a function pointer, of a boxed function or of a `dyn FnMut`, or of
//! another such borrow, handed where a function is taken: by the standard library's methods of
//! options, iterators, vectors, maps and text, and by generic code, which hands it on, keeps it or
//! borrows it again. Each call reaches the closure the borrow leads to, which its owner calls
//! again after and drops.

use std::collections::HashMap;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn applied<F: FnMut(u32) -> u32>(mut callable: F) -> u32 {
    callable(4) + callable(5)
}

fn shared<F: Fn(u32) -> u32>(callable: F) -> u32 {
    callable(4)
}

fn lent<F: FnMut(u32) -> u32>(callable: &mut F) -> u32 {
    let mut again = callable;
    applied(&mut again) + applied(&mut *again)
}

fn visited<F: FnMut(u32)>(visitor: &mut F) {
    [1, 2].into_iter().for_each(&mut *visitor);
    [3].into_iter().for_each(visitor);
    println!();
}

fn each<I: Iterator<Item = u32>, F: FnMut(u32)>(items: I, mut visitor: F) {
    items.for_each(&mut visitor);
    visitor(9);
}

struct Held<F>(F);

impl<F: FnMut(u32) -> u32> Held<F> {
    fn run(&mut self) -> u32 {
        (self.0)(1)
    }
}

fn mapped(items: &[u32], callable: &mut &mut dyn FnMut(u32) -> u32) -> Vec<u32> {
    items.iter().copied().map(callable).collect()
}

fn iterators() {
    let mut total = 0;
    let mut adds = |item: u32| {
        total += item;
        total
    };
    println!("{:?}", Some(3).map(&mut adds));
    let sums: Vec<u32> = [1, 2].into_iter().map(&mut adds).collect();
    println!("{sums:?}");
    let mut seen = 0;
    let mut odd = |item: &u32| {
        seen += 1;
        item % 2 == 1
    };
    let kept: Vec<u32> = [1, 2, 3].into_iter().filter(&mut odd).collect();
    println!("{kept:?}");
    let mut joins = |left: u32, right: u32| left * 10 + right;
    println!("{}", [1, 2].into_iter().fold(0, &mut joins));
    println!("{:?}", [1, 2].into_iter().reduce(&mut joins));
    let mut counts = 0;
    let mut counted = || {
        counts += 1;
        (counts < 3).then_some(counts)
    };
    let listed: Vec<u32> = std::iter::from_fn(&mut counted).collect();
    println!("{listed:?} {:?}", counted());
    visited(&mut |item| print!("{item} "));
    each(1..3, |item| println!("each {item}"));
    println!("{seen}");
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "the borrowed closure makes the value"
)]
fn collections() {
    let mut odd = |item: &u32| item % 2 == 1;
    let mut items = vec![1, 2, 3];
    items.retain(&mut odd);
    println!("{items:?}");
    let mut compares = |left: &u32, right: &u32| right.cmp(left);
    items.sort_by(&mut compares);
    println!("{items:?}");
    println!(
        "{:?}",
        items
            .iter()
            .copied()
            .max_by(|left, right| compares(left, right))
    );
    let mut makes = || 4;
    println!("{}", None.unwrap_or_else(&mut makes));
    let mut map = HashMap::new();
    println!("{}", map.entry(1).or_insert_with(&mut makes));
    let mut splits = |letter: char| letter == ',';
    let parts: Vec<&str> = "a,b".split(&mut splits).collect();
    println!("{parts:?}");
}

fn nested() {
    let mut total = 0;
    let mut adds = |item: u32| {
        total += item;
        total
    };
    let mut one = &mut adds;
    println!("{}", applied(&mut one));
    let mut two = &mut one;
    println!("{}", applied(&mut two));
    println!("{}", lent(&mut two));
    println!("{}", Held(&mut two).run());
    println!("{:?}", Some(3).map(&mut two));
    let sums: Vec<u32> = [1, 2].into_iter().map(&mut two).collect();
    println!("{sums:?} {total}");
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a borrow is what the fixture hands over"
)]
#[expect(
    clippy::unnecessary_map_on_constructor,
    reason = "the callable is handed to `map`"
)]
fn objects() {
    let mut total = 0;
    let mut adds = |item: u32| {
        total += item;
        total
    };
    let mut held: &mut dyn FnMut(u32) -> u32 = &mut adds;
    println!("{}", applied(&mut held));
    println!("{}", lent(&mut held));
    println!("{}", Held(&mut held).run());
    println!("{:?}", mapped(&[1, 2], &mut held));
    println!("{:?}", Some(1).map(held));
    let mut boxed: Box<dyn FnMut(u32) -> u32> = Box::new(|item| item + 1);
    println!("{} {}", applied(&mut boxed), applied(&mut &mut boxed));
    println!(
        "{:?} {:?}",
        Some(1).map(&mut boxed),
        Some(2).map(&mut *boxed)
    );
    let mut pointer: fn(u32) -> u32 = |item| item * 3;
    println!("{} {}", applied(&mut pointer), applied(&mut &mut pointer));
    println!(
        "{:?} {:?}",
        Some(5).map(&mut pointer),
        Some(6).map(&pointer)
    );
    let mut nested = &mut pointer;
    println!("{:?}", Some(7).map(&mut nested));
    let doubles = |item: u32| item * 2;
    println!("{} {}", shared(&doubles), shared(&&doubles));
    let held: &dyn Fn(u32) -> u32 = &doubles;
    println!("{} {}", shared(held), shared(&held));
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a borrow is what the fixture hands over"
)]
fn owning() {
    let noisy = Noisy("owned");
    let mut named = move |item: u32| format!("{} {item}", noisy.0);
    println!("{:?}", Some(1).map(&mut named));
    let names: Vec<String> = [2, 3].into_iter().map(&mut named).collect();
    println!("{names:?}");
    println!("{}", named(4));
}

pub fn main() {
    iterators();
    collections();
    nested();
    objects();
    owning();
}
