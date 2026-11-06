//! A map's keys or values taken by value: `into_keys` and `into_values` of a hash map and a
//! B-tree map. Each item drops the half it does not give as it is taken, what is left drops with
//! the iterator, and generic code consumes them as any other iterator.

use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn tree() -> BTreeMap<Noisy, Noisy> {
    BTreeMap::from([
        (Noisy("key-a"), Noisy("value-a")),
        (Noisy("key-b"), Noisy("value-b")),
        (Noisy("key-c"), Noisy("value-c")),
    ])
}

/// The first item, the rest dropped with the iterator as the function returns.
fn first_of<Items: Iterator>(mut items: Items) -> Option<Items::Item> {
    items.next()
}

fn counted<Items: Iterator>(items: Items) -> usize {
    items.count()
}

pub fn main() {
    let mut pairs = tree().into_iter();
    println!("first pair {:?}", pairs.next());
    drop(pairs);
    let hashed = HashMap::from([(Noisy("hash-pair-key"), Noisy("hash-pair-value"))]).into_iter();
    println!("hint {:?}", hashed.size_hint());
    drop(hashed);
    println!("after pairs");

    let mut keys = tree().into_keys();
    println!("first key {:?}", keys.next());
    println!("hint {:?}", keys.size_hint());
    drop(keys);
    println!("after keys");

    let mut values = tree().into_values();
    println!("last value {:?}", values.next_back());
    println!("len {}", values.len());
    drop(values);
    println!("after values");

    println!("generic first {:?}", first_of(tree().into_keys()));
    println!("generic count {}", counted(tree().into_values()));
    let collected: Vec<Noisy> = tree().into_values().collect();
    println!("collected {collected:?}");
    drop(collected);

    let hashed = HashMap::from([(Noisy("hash-key"), Noisy("hash-value"))]);
    let keys: Vec<Noisy> = hashed.into_keys().collect();
    println!("hash keys {keys:?}");
    drop(keys);
    let hashed = HashMap::from([(Noisy("hash-key-2"), Noisy("hash-value-2"))]);
    println!("hash values {}", hashed.into_values().count());

    let lengths: Vec<usize> =
        BTreeMap::from([(1, String::from("one")), (2, String::from("three"))])
            .into_values()
            .map(|text| text.len())
            .collect();
    println!("lengths {lengths:?}");
    let sum: u32 = BTreeMap::from([(3_u32, 'c'), (1, 'a')]).into_keys().sum();
    println!("sum {sum}");
}

/// A value whose drop panics where it is named so.
#[derive(Debug)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
        if self.0 == "explodes" {
            panic!("a value's drop panicked");
        }
    }
}

/// The value beside the key being taken panics as it drops: the key goes as the panic unwinds,
/// then the pairs the iterator still holds.
pub fn panic_case_other_half_panics() {
    let map = BTreeMap::from([
        (Noisy("kept-key"), Loud("explodes")),
        (Noisy("left-key"), Loud("left-value")),
    ]);
    let mut keys = map.into_keys();
    let first = keys.next();
    println!("never reached {first:?}");
}
