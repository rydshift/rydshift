//! Maps and sets are keyed by what Rust compares and hashes: tuples, text, characters, enums and
//! structs that derive their comparisons.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Suit {
    Clubs,
    Hearts,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Card {
    suit: Suit,
    rank: u8,
}

pub fn main() {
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
    let mut ordered: BTreeMap<(u8, String), u32> = BTreeMap::new();
    ordered.insert((2, "b".to_string()), 1);
    ordered.insert((1, "z".to_string()), 2);
    ordered.insert((2, "a".to_string()), 3);
    println!("{ordered:?}");
    let letters: BTreeSet<char> = "hello world"
        .chars()
        .filter(|letter| *letter != ' ')
        .collect();
    println!("{letters:?}");
    let mut hand: BTreeSet<Card> = BTreeSet::new();
    hand.insert(Card {
        suit: Suit::Hearts,
        rank: 2,
    });
    hand.insert(Card {
        suit: Suit::Clubs,
        rank: 9,
    });
    hand.insert(Card {
        suit: Suit::Clubs,
        rank: 3,
    });
    println!("{hand:?}");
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
    println!("{by_suit:?}");
    let mut words: HashMap<String, usize> = HashMap::new();
    for word in "a b a c b a".split(' ') {
        *words.entry(word.to_string()).or_insert(0) += 1;
    }
    let mut counted: Vec<(&String, &usize)> = words.iter().collect();
    counted.sort();
    println!("{counted:?}");
    println!("{:?}", ordered.range((1, "zz".to_string())..).next());
}
