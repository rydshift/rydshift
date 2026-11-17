//! Covers: fixtures::iterators, fixtures::iterator_steps, fixtures::iterator_consumers.
//! Every standard adapter and consumer once, and which items each reads, in what order, through
//! which method, and where it leaves the iterator: `zip` by position, `eq` of trusted lengths,
//! `max` by `Ord::max`, `by_ref`, `nth` and `last` of a chain, a flattened size hint; consumers
//! that compare, sort-check, sum and collect into `Option` and `Result`, dropping what they read.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::kit::{Tick, ticks};

#[derive(Clone, Debug)]
struct Counter {
    current: i32,
    end: i32,
}

impl Iterator for Counter {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        (self.current < self.end).then(|| {
            self.current += 1;
            self.current - 1
        })
    }
}

/// Says when it is compared, by `lt` or by `cmp`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Key(i32);

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    fn lt(&self, other: &Self) -> bool {
        println!("lt {} {}", self.0, other.0);
        self.0 < other.0
    }
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

fn shown(value: &i32) -> i32 {
    println!("map {value}");
    *value
}

fn stepped(value: i32) -> i32 {
    println!("step {value}");
    value
}

fn every_adapter() {
    let mut log = Vec::new();
    let inspected: Vec<_> = (0..5)
        .inspect(|value| log.push(*value))
        .map(|value| value * 2)
        .take(3)
        .collect();
    println!("{inspected:?} {log:?}");
    println!(
        "{:?} {:?}",
        (0..8).filter(|value| value % 2 == 0).collect::<Vec<_>>(),
        [1, 2, 3, 4]
            .into_iter()
            .filter_map(|value| (value % 2 == 0).then_some(value * 10))
            .collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?} {:?}",
        ['a', 'b'].into_iter().enumerate().collect::<Vec<_>>(),
        [1, 2, 3].into_iter().zip(['a']).collect::<Vec<_>>(),
        [1, 2].into_iter().chain([3, 4]).collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        (0..10).take(3).collect::<Vec<_>>(),
        (0..5).skip(3).collect::<Vec<_>>(),
        (0..8).take_while(|value| *value < 4).collect::<Vec<_>>(),
        (0..8).skip_while(|value| *value < 4).collect::<Vec<_>>()
    );
    let mut peekable = [2, 4].into_iter().peekable();
    println!("{:?}", peekable.peek());
    println!(
        "{:?} {:?}",
        peekable.next(),
        (1..4)
            .flat_map(|value| [value, value * 10])
            .collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?}",
        [vec![1, 2], vec![3]]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>(),
        (1..5)
            .scan(0, |state, value| {
                *state += value;
                Some(*state)
            })
            .collect::<Vec<_>>()
    );
    println!(
        "{} {} {} {}",
        (1..5).fold(0, |total, value| std::hint::black_box(total) + value),
        (1..5).sum::<i32>(),
        (1..5).product::<i32>(),
        (3..8).count()
    );
    println!(
        "{:?} {:?} {:?}",
        [3, 1, 4, 1].into_iter().min(),
        [3, 1, 4, 4].into_iter().max(),
        ["bbb", "a", "cc"].into_iter().min_by_key(|text| text.len())
    );
    println!(
        "{:?} {:?} {} {}",
        [1, 4, 2].into_iter().max_by(|left, right| left.cmp(right)),
        (5..10).position(|value| value == 8),
        (0..5).any(|value| value == 3),
        (1..5).all(|value| value > 0)
    );
    println!(
        "{:?} {:?} {:?}",
        (0..10).find(|value| value * value > 20),
        (0..4).last(),
        (10..20).nth(3)
    );
    let map: HashMap<_, _> = [(2, "b"), (1, "a")].into_iter().collect();
    let mut pairs: Vec<_> = map.into_iter().collect();
    pairs.sort();
    println!(
        "{:?} {pairs:?}",
        ['R', 'u', 's', 't'].into_iter().collect::<String>()
    );
    println!(
        "{:?} {:?}",
        [Some(1), Some(2)].into_iter().collect::<Option<Vec<_>>>(),
        [Ok::<i32, &str>(1), Err("bad")]
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
    );
    println!(
        "{:?} {:?} {:?}",
        (0..).take(3).collect::<Vec<_>>(),
        (1..=10).rev().step_by(3).collect::<Vec<_>>(),
        "a🦀b".chars().rev().collect::<String>()
    );
    let values = std::hint::black_box(vec![1, 2, 3]);
    println!(
        "{:?}",
        std::hint::black_box(values.iter())
            .copied()
            .collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?}",
        Counter { current: 1, end: 5 }
            .map(|value| value * value)
            .collect::<Vec<_>>(),
        Counter { current: 0, end: 8 }
            .filter(|value| value % 3 == 0)
            .collect::<Vec<_>>()
    );
    println!(
        "{} {:?}",
        Counter { current: 1, end: 5 }.sum::<i32>(),
        Counter { current: 0, end: 5 }.take(0).collect::<Vec<_>>()
    );
}

fn reads() {
    let left = [1, 2, 3, 4];
    let right = [10, 20];
    let zipped: Vec<(i32, &i32)> = left.iter().map(shown).zip(right.iter()).collect();
    let mut pairs = left.iter().map(shown).zip(right.iter());
    println!(
        "{zipped:?} {:?} {:?} {:?}",
        pairs.next_back(),
        pairs.next(),
        pairs.next()
    );
    let owned: Vec<(i32, i32)> = vec![1, 2, 3]
        .into_iter()
        .map(stepped)
        .zip(vec![7])
        .collect();
    println!(
        "{owned:?} {}",
        left.iter().map(shown).eq(right.iter().copied())
    );
    println!(
        "{:?} {:?}",
        [Key(3), Key(1), Key(3)].into_iter().max(),
        [Key(3), Key(1), Key(1)].into_iter().min()
    );
    println!("{:?}", left.iter().max_by_key(|value| Key(**value % 3)));
    let mut range = 0..=5;
    println!("{:?} {range:?}", range.by_ref().find(|value| *value == 5));
    let mut source = (0..10).map(stepped);
    let taken: Vec<i32> = source.by_ref().take(2).collect();
    println!(
        "{taken:?} {:?} {:?}",
        source.next(),
        (0..20).skip(3).step_by(4).collect::<Vec<_>>()
    );
    let mut chain = (0..3).chain(10..13);
    println!(
        "{:?} {:?} {:?}",
        chain.nth(3),
        chain.last(),
        (0..3).chain(5..9).count()
    );
    let nested = [vec![1, 2], vec![], vec![3]];
    let options = [Some(1), None, Some(3)];
    println!(
        "{:?} {:?}",
        nested.iter().flatten().copied().collect::<Vec<i32>>(),
        nested.iter().flatten().size_hint()
    );
    println!(
        "{:?} {:?}",
        options.iter().flatten().size_hint(),
        options.iter().flatten().count()
    );
    let mut peek = [1, 2, 3].iter().peekable();
    println!("{:?}", peek.peek());
    println!("{:?}", peek.next_if(|value| **value == 1));
    println!("{:?}", peek.next_back());
    println!(
        "{:?}",
        (1..=4)
            .rev()
            .enumerate()
            .map(|(index, value)| index as i32 * value)
            .sum::<i32>()
    );
    println!("{:?}", (1..6).fold(0u64, |total, value| total * 10 + value));
    let mut squares = (1..100).map(|value: u64| value * value);
    println!(
        "{:?} {:?}",
        squares.position(|value| value > 50),
        squares.next()
    );
    println!(
        "{:?} {:?}",
        std::iter::repeat_n(4, 3).rev().collect::<Vec<_>>(),
        "a,b,,c"
            .chars()
            .filter(|character| *character != ',')
            .rev()
            .collect::<String>()
    );
}

fn consumers() {
    println!(
        "eq {} {}",
        ticks(10..12).into_iter().eq(ticks(10..12)),
        ticks(20..23).into_iter().eq(ticks(20..21))
    );
    println!(
        "ne {} cmp {:?}",
        ticks(30..32).into_iter().ne(ticks(31..33)),
        ticks(40..42).into_iter().cmp(ticks(40..43))
    );
    println!(
        "partial {:?} lt {}",
        ticks(50..52).into_iter().partial_cmp(ticks(49..51)),
        ticks(60..61).into_iter().lt(ticks(61..62))
    );
    println!(
        "ge {} sorted {}",
        ticks(70..72).into_iter().ge(ticks(70..72)),
        ticks(80..83).into_iter().is_sorted()
    );
    println!(
        "unsorted {}",
        vec![Tick(92), Tick(91), Tick(93)].into_iter().is_sorted()
    );
    let total: u32 = ticks(100..103)
        .into_iter()
        .map(|item| u32::from(item.0))
        .sum();
    let product: u32 = ticks(2..4)
        .into_iter()
        .map(|item| u32::from(item.0))
        .product();
    println!("sum {total} product {product}");
    let all: Option<Vec<Tick>> = ticks(110..113).into_iter().map(Some).collect();
    println!("all {}", all.map_or(0, |gathered| gathered.len()));
    let stopped: Option<Vec<Tick>> = ticks(120..124)
        .into_iter()
        .map(|item| if item.0 == 122 { None } else { Some(item) })
        .collect();
    println!("stopped {}", stopped.is_none());
    let failed: Result<Vec<Tick>, String> = ticks(130..134)
        .into_iter()
        .map(|item| {
            if item.0 == 131 {
                Err(format!("bad {}", item.0))
            } else {
                Ok(item)
            }
        })
        .collect();
    match failed {
        Ok(gathered) => println!("gathered {}", gathered.len()),
        Err(message) => println!("failed {message}"),
    }
    let wrapped: Vec<Result<u32, String>> = [1u32, 2].into_iter().map(Ok).collect();
    let errors: Vec<Result<u32, u32>> = [3u32].into_iter().map(Err).collect();
    println!("{wrapped:?} {errors:?}");
}

/// A struct holding an adapter at a type parameter it does not bound: a value of it is made
/// only of a function the adapter's impl of `Iterator` takes.
struct Held<F> {
    filtered: std::iter::Filter<std::vec::IntoIter<u32>, F>,
}

fn held(threshold: u32) -> Held<impl FnMut(&u32) -> bool> {
    Held {
        filtered: vec![5_u32, 10, 15, 20]
            .into_iter()
            .filter(move |value| *value > threshold),
    }
}

fn held_adapters() {
    let mut held = held(9);
    let _ = held.filtered.next();
    println!("held {:?}", held.filtered.collect::<Vec<_>>());
}

pub fn main() {
    every_adapter();
    held_adapters();
    reads();
    consumers();
    println!("end");
}
