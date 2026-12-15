//! Covers: fixtures::function_pointer_keys.
//! Function pointers hashed, ordered and written by their addresses: the keys of hash and tree
//! sets and maps, sorted, compared by every operator and through a bound, and shown by `{:p}` and
//! `Debug` alike. No address is printed: only what must hold of them.

#![expect(
    unpredictable_function_pointer_comparisons,
    reason = "what is tested is that the pointers of these distinct functions compare as their addresses do"
)]

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::{Debug, Pointer};
use std::hash::{DefaultHasher, Hash, Hasher};

type Scale = fn(i32) -> i32;

fn doubled(value: i32) -> i32 {
    value.wrapping_mul(2)
}

fn tripled(value: i32) -> i32 {
    value.wrapping_mul(3)
}

fn negated(value: i32) -> i32 {
    value.wrapping_neg()
}

fn hashed(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn shown<T: Debug + Pointer>(value: T) -> bool {
    let text = format!("{value:p}");
    text.starts_with("0x") && text.len() > 2 && text == format!("{value:?}")
}

fn largest<T: Ord + Copy>(values: &[T]) -> Option<T> {
    values.iter().copied().max()
}

fn keys() {
    let mut set: HashSet<Scale> = HashSet::new();
    println!(
        "{} {} {}",
        set.insert(doubled),
        set.insert(tripled),
        set.insert(doubled)
    );
    println!(
        "{} {}",
        set.contains(&(tripled as Scale)),
        set.contains(&(negated as Scale))
    );

    let mut counts: HashMap<Scale, u32> = HashMap::new();
    for scale in [doubled as Scale, tripled, doubled, negated, doubled] {
        *counts.entry(scale).or_default() += 1;
    }
    println!(
        "{:?} {:?}",
        counts.get(&(doubled as Scale)),
        counts.get(&(negated as Scale))
    );

    let ordered: BTreeSet<Scale> = [negated as Scale, doubled, tripled, doubled].into();
    let addresses: Vec<usize> = ordered.iter().map(|scale| *scale as usize).collect();
    println!("{} {}", ordered.len(), addresses.is_sorted());

    let mut named: BTreeMap<Scale, &str> = BTreeMap::new();
    named.insert(doubled, "doubled");
    named.insert(tripled, "tripled");
    println!("{:?}", named.get(&(tripled as Scale)));
    println!("{:?} {}", named.remove(&(negated as Scale)), named.len());
}

fn orders() {
    let mut scales: [Scale; 3] = [negated, doubled, tripled];
    scales.sort();
    let sorted = scales.windows(2).all(|pair| pair.first() < pair.last());
    println!("{sorted}");

    let (first, second) = (doubled as Scale, tripled as Scale);
    let by_address = (first as usize).cmp(&(second as usize));
    println!("{}", first.cmp(&second) == by_address);
    println!("{}", first.partial_cmp(&second) == Some(by_address));
    let before = by_address == Ordering::Less;
    println!(
        "{} {}",
        (first < second) == before,
        (first <= second) == before
    );
    println!(
        "{} {}",
        (first > second) != before,
        (first >= second) != before
    );
    println!(
        "{}",
        first.max(second) as usize == (first as usize).max(second as usize)
    );
    println!(
        "{}",
        largest(&scales).map(|scale| scale as usize) == scales.last().map(|scale| *scale as usize)
    );
}

fn texts() {
    println!("{} {}", shown(doubled as Scale), shown(tripled as Scale));
    println!(
        "{}",
        format!("{:p}", doubled as Scale) == format!("{:#x}", doubled as Scale as usize)
    );
    println!("{}", format!("{:#p}", doubled as Scale).len());
    println!(
        "{}",
        hashed(&(doubled as Scale)) == hashed(&(doubled as Scale as usize))
    );
    println!("{:?}", Some(doubled as Scale) == Some(tripled as Scale));
}

pub fn main() {
    keys();
    orders();
    texts();
}
