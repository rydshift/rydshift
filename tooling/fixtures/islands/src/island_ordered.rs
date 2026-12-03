//! Ordered maps and sets across an island's boundary, of keys the standard library compares:
//! lent, given back and changed through a mutable borrow. What the island answers goes on as a
//! map the program made does.

use std::collections::{BTreeMap, BTreeSet};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn totals(scores: &BTreeMap<String, Vec<u32>>) -> BTreeMap<String, u32> {
    set_aside!();
    scores
        .iter()
        .map(|(name, points)| (name.clone(), points.iter().sum()))
        .collect()
}

fn distinct(values: &[u16]) -> BTreeSet<u16> {
    set_aside!();
    values.iter().copied().collect()
}

fn counted(counts: &mut BTreeMap<(char, u8), u32>, word: &str) {
    set_aside!();
    for (letter, position) in word.chars().zip([0_u8, 1, 2].into_iter().cycle()) {
        let count = counts.entry((letter, position)).or_insert(0);
        *count = count.wrapping_add(1);
    }
}

fn smallest(set: BTreeSet<Option<i64>>) -> Option<Option<i64>> {
    set_aside!();
    set.first().copied()
}

pub fn main() {
    let mut scores = BTreeMap::new();
    scores.insert("cy".to_owned(), vec![10]);
    scores.insert("ada".to_owned(), vec![3, 4]);
    scores.insert("bo".to_owned(), Vec::new());
    let mut answered = totals(&scores);
    println!("{answered:?}");
    answered.insert("aa".to_owned(), 1);
    answered.remove("bo");
    println!(
        "{answered:?} {:?} {}",
        answered.range("b".to_owned()..).next(),
        answered.len()
    );
    let set = distinct(&[5, 1, 5, 3]);
    println!("{set:?} {} {}", set.contains(&3), set.contains(&4));
    let mut counts = BTreeMap::new();
    counts.insert(('z', 0), 7);
    counted(&mut counts, "abcab");
    println!("{counts:?}");
    println!("{:?}", smallest(BTreeSet::from([Some(4), None, Some(-2)])));
    println!("{:?}", smallest(BTreeSet::new()));
    // Many keys, so the tree the island's answer is built into has more than one level.
    let many: Vec<u16> = (0..200).rev().collect();
    let wide = distinct(&many);
    println!(
        "{} {:?} {:?} {:?}",
        wide.len(),
        wide.first(),
        wide.last(),
        wide.range(97..100).collect::<Vec<_>>()
    );
}
