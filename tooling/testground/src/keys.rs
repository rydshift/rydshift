//! Covers: fixtures::borrowed_collection_keys, fixtures::collection_keys,
//! fixtures::hash_key_comparisons, fixtures::collection_option_values, fixtures::set_operators.
//! Keys as Rust compares and hashes them: tuples, text, characters, derived enums and structs; a
//! stored key queried through the crate's `Borrow<str>`; which side of the comparison a map asks
//! (the given key, but the stored one for `entry`); options, nested options and units as values;
//! set operators of borrowed sets; an operator's witness under each overflow decision.

use std::borrow::Borrow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};
use std::ops::Add;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum Suit {
    Clubs,
    Hearts,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Card {
    suit: Suit,
    rank: u8,
}

#[derive(Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Name(String);

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.0
    }
}

type Stable = BuildHasherDefault<DefaultHasher>;

/// Says which side of a comparison it is.
struct Sided(&'static str);

impl PartialEq for Sided {
    fn eq(&self, other: &Self) -> bool {
        println!("{} == {}", self.0, other.0);
        true
    }
}

impl Eq for Sided {}

impl Hash for Sided {
    fn hash<H: Hasher>(&self, state: &mut H) {
        1_u8.hash(state);
    }
}

fn derived() {
    let mut grid: HashMap<(i32, i32), char> = HashMap::new();
    grid.insert((0, 0), 'a');
    grid.insert((0, 1), 'b');
    grid.insert((0, 0), 'c');
    println!(
        "{} {:?} {:?}",
        grid.len(),
        grid.get(&(0, 0)),
        grid.get(&(1, 0))
    );
    let ordered = BTreeMap::from([
        ((2, "b".to_owned()), 1),
        ((1, "z".to_owned()), 2),
        ((2, "a".to_owned()), 3),
    ]);
    println!(
        "{ordered:?} {:?}",
        ordered.range((1, "zz".to_owned())..).next()
    );
    let letters: BTreeSet<char> = "hello world"
        .chars()
        .filter(|letter| *letter != ' ')
        .collect();
    let hand = BTreeSet::from([
        Card {
            suit: Suit::Hearts,
            rank: 2,
        },
        Card {
            suit: Suit::Clubs,
            rank: 9,
        },
        Card {
            suit: Suit::Clubs,
            rank: 3,
        },
    ]);
    println!("{letters:?} {hand:?}");
    let seen: HashSet<Card> = hand.iter().cloned().collect();
    println!(
        "{} {}",
        seen.contains(&Card {
            suit: Suit::Clubs,
            rank: 3
        }),
        seen.contains(&Card {
            suit: Suit::Hearts,
            rank: 3
        })
    );
    let mut by_suit: BTreeMap<Suit, Vec<u8>> = BTreeMap::new();
    for card in &hand {
        by_suit.entry(card.suit).or_default().push(card.rank);
    }
    let mut words: HashMap<String, usize> = HashMap::new();
    for word in "a b a c b a".split(' ') {
        *words.entry(word.to_owned()).or_insert(0) += 1;
    }
    let mut counted: Vec<(&String, &usize)> = words.iter().collect();
    counted.sort();
    println!("{by_suit:?} {counted:?}");
}

fn borrowed() {
    let mut hash_map: HashMap<Name, i32, Stable> = HashMap::default();
    hash_map.insert(Name("alpha".to_owned()), 10);
    if let Some(value) = hash_map.get_mut("alpha") {
        *value += 2;
    }
    println!(
        "{:?} {}",
        hash_map.get("alpha"),
        hash_map.contains_key("beta")
    );
    println!(
        "{:?} {:?}",
        hash_map.get_key_value("alpha"),
        hash_map.get_key_value("none")
    );
    println!("{:?}", hash_map.remove_entry("alpha"));
    let mut hash_set: HashSet<Name, Stable> = HashSet::default();
    hash_set.insert(Name("beta".to_owned()));
    println!("{:?} {}", hash_set.get("beta"), hash_set.contains("beta"));
    println!("{}", hash_set.remove("beta"));
    let mut tree_map = BTreeMap::from([(Name("gamma".to_owned()), 20)]);
    if let Some(value) = tree_map.get_mut("gamma") {
        *value += 3;
    }
    println!(
        "{:?} {}",
        tree_map.get("gamma"),
        tree_map.contains_key("delta")
    );
    println!(
        "{:?} {:?}",
        tree_map.get_key_value("gamma"),
        tree_map.get_key_value("none")
    );
    println!("{:?}", tree_map.remove_entry("gamma"));
    let mut tree_set = BTreeSet::from([Name("delta".to_owned())]);
    println!("{:?} {}", tree_set.get("delta"), tree_set.contains("delta"));
    println!("{}", tree_set.remove("delta"));
}

fn sides() {
    let mut map = HashMap::new();
    map.insert(Sided("stored"), 10);
    println!("insert {:?}", map.insert(Sided("inserted"), 11));
    println!("get {:?}", map.get(&Sided("got")));
    println!("contains {}", map.contains_key(&Sided("asked")));
    *map.entry(Sided("entered")).or_insert(0) += 1;
    println!("remove {:?}", map.remove(&Sided("removed")));
    let mut set = HashSet::from([Sided("member")]);
    println!(
        "set {} {}",
        set.contains(&Sided("sought")),
        set.insert(Sided("again"))
    );
}

fn option_values() {
    let mut scores: HashMap<&str, Option<u32>> = HashMap::from([("ada", Some(3)), ("bob", None)]);
    println!(
        "{:?} {:?} {:?}",
        scores.get("ada"),
        scores.get("bob"),
        scores.get("cy")
    );
    if let Some(slot) = scores.get_mut("bob") {
        *slot = Some(7);
    }
    println!("{:?}", scores.get("bob").copied().flatten());
    let nested: Vec<Option<Option<u8>>> = vec![None, Some(None), Some(Some(4))];
    for value in &nested {
        match value {
            None => println!("none"),
            Some(None) => println!("some none"),
            Some(Some(inner)) => println!("some some {inner}"),
        }
    }
    let units: Vec<Option<()>> = vec![Some(()), None, Some(())];
    println!(
        "{nested:?} {} {units:?} {}",
        nested.iter().flatten().flatten().count(),
        units.iter().filter(|unit| unit.is_some()).count()
    );
    let mut ordered: BTreeMap<u8, Option<Option<&str>>> =
        BTreeMap::from([(2, Some(None)), (1, Some(Some("one"))), (3, None)]);
    println!("{ordered:?} {:?}", ordered.remove(&2));
    let mut queue: VecDeque<Option<i8>> = VecDeque::new();
    queue.push_back(None);
    queue.push_front(Some(-1));
    println!(
        "{:?} {:?} {:?}",
        queue.pop_back(),
        queue.pop_back(),
        queue.pop_back()
    );
}

fn added<T: Add<Output = T>>(left: T, right: T) -> T {
    left + right
}

#[cfg_attr(rydshift, rydshift_tool::translate(integers = "wrapping"))]
fn wrapping_witness() -> u8 {
    added(20, 22)
}

#[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
fn checked_witness() -> u8 {
    [40, 2].into_iter().sum()
}

fn operators() {
    let hash_left = HashSet::from([1, 2, 3]);
    let hash_right = HashSet::from([2, 3, 4]);
    for result in [
        &hash_left & &hash_right,
        &hash_left | &hash_right,
        &hash_left ^ &hash_right,
        &hash_left - &hash_right,
    ] {
        let mut values: Vec<_> = result.into_iter().collect();
        values.sort();
        println!("{values:?}");
    }
    let tree_left = BTreeSet::from([1, 2, 3]);
    let tree_right = BTreeSet::from([2, 3, 4]);
    println!(
        "{:?} {:?} {:?} {:?}",
        &tree_left & &tree_right,
        &tree_left | &tree_right,
        &tree_left ^ &tree_right,
        &tree_left - &tree_right
    );
    println!("{} {}", wrapping_witness(), checked_witness());
}

pub fn main() {
    derived();
    borrowed();
    sides();
    option_values();
    operators();
}
