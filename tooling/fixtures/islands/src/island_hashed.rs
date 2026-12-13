//! Hash maps and sets of the standard library's hasher across an island's boundary, of keys it
//! hashes alone: lent, given back and changed through a mutable borrow, and the hasher on its
//! own. An island keeps such a map in the order its entries were inserted, as the program does,
//! so each side walks one in the same order, and the room it has crosses with it.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// The keys of `map` in the order the island walks them.
fn walked(map: &HashMap<String, u32>) -> Vec<String> {
    set_aside!();
    map.keys().cloned().collect()
}

/// The total of each name's points, in a map the island builds.
fn totals(scores: &HashMap<String, Vec<u32>>) -> HashMap<String, u32> {
    set_aside!();
    scores
        .iter()
        .map(|(name, points)| (name.clone(), points.iter().sum()))
        .collect()
}

/// A map the island fills with `count` keys and takes one out of, and the order it walks it in.
fn built(count: u32) -> (HashMap<String, u32>, Vec<String>) {
    set_aside!();
    let mut map = HashMap::new();
    for index in 0..count {
        map.insert(format!("k{index}"), index);
    }
    map.remove("k3");
    let order = map.keys().cloned().collect();
    (map, order)
}

fn counted(counts: &mut HashMap<char, u32>, word: &str) {
    set_aside!();
    for letter in word.chars() {
        let count = counts.entry(letter).or_insert(0);
        *count = count.wrapping_add(1);
    }
}

fn distinct(values: &[u16]) -> HashSet<u16> {
    set_aside!();
    values.iter().copied().collect()
}

/// The elements of `set` in the order the island walks them.
fn members(set: HashSet<(u8, bool)>) -> Vec<(u8, bool)> {
    set_aside!();
    set.into_iter().collect()
}

fn hashed(state: &RandomState, text: &str) -> u64 {
    set_aside!();
    state.hash_one(text)
}

/// The entries of `map` by their keys, which no walk of a map of random keys is in.
fn sorted<Key: Ord + Clone, Value: Clone>(map: &HashMap<Key, Value>) -> Vec<(Key, Value)> {
    let mut entries: Vec<(Key, Value)> = map
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    entries
}

pub fn main() {
    let mut scores = HashMap::new();
    scores.insert("cy".to_owned(), vec![10]);
    scores.insert("ada".to_owned(), vec![3, 4]);
    scores.insert("bo".to_owned(), Vec::new());
    let mut answered = totals(&scores);
    println!("{:?} {}", sorted(&answered), answered.capacity());
    answered.insert("aa".to_owned(), 1);
    answered.remove("bo");
    println!(
        "{:?} {} {}",
        sorted(&answered),
        answered.len(),
        answered.capacity()
    );
    println!(
        "{}",
        walked(&answered) == answered.keys().cloned().collect::<Vec<_>>()
    );
    let (made, order) = built(20);
    // Whether the room of the entry taken out is room again depends on where the random keys of
    // the hasher put its neighbours.
    println!(
        "{} {} {}",
        made.len(),
        matches!(made.capacity(), 27 | 28),
        made.keys().cloned().collect::<Vec<_>>() == order
    );
    // Room beyond what the map holds crosses with it.
    let mut roomy = HashMap::with_capacity(100);
    roomy.insert("x".to_owned(), 1);
    println!("{:?} {}", walked(&roomy), roomy.capacity());
    let mut counts = HashMap::new();
    counts.insert('z', 7);
    counted(&mut counts, "abcab");
    println!("{:?} {}", sorted(&counts), counts.capacity());
    let set = distinct(&[5, 1, 5, 3]);
    let mut listed: Vec<u16> = set.iter().copied().collect();
    listed.sort_unstable();
    println!(
        "{listed:?} {} {} {}",
        set.contains(&3),
        set.contains(&4),
        set.capacity()
    );
    let pairs = HashSet::from([(1, true), (2, false), (3, true)]);
    println!(
        "{}",
        members(pairs.clone()) == pairs.iter().copied().collect::<Vec<_>>()
    );
    let nothing = totals(&HashMap::new());
    println!("{} {}", nothing.len(), nothing.capacity());
    let state = RandomState::new();
    println!("{}", hashed(&state, "word") == state.hash_one("word"));
}
