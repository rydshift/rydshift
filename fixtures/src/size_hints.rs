//! What iterators say they hold, before and while they are walked. A collection reserves by the
//! lower bound, so a hint that differs from Rust's changes how often a table grows.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

fn show<I: Iterator>(label: &str, iterator: &I) {
    println!("{label}: {:?}", iterator.size_hint());
}

fn sources() {
    let values = [1, 2, 3, 4, 5, 6];
    show("slice", &values.iter());
    show("range", &(0..10));
    show("range inclusive", &(0..=10));
    show("range from", &(5..));
    show("empty range", &(values.len()..2));
    show("once", &std::iter::once(1));
    show("empty", &std::iter::empty::<i32>());
    show("repeat", &std::iter::repeat(1));
    show("repeat n", &std::iter::repeat_n(1, 4));
    show("from fn", &std::iter::from_fn(|| Some(1)));
    show(
        "successors",
        &std::iter::successors(Some(1), |value| Some(value + 1)),
    );
    show("option", &Some(1).into_iter());
    show("none", &None::<i32>.into_iter());
    show("windows", &values.windows(2));
    show("chunks", &values.chunks(4));
    show("chunks exact", &values.chunks_exact(values.len() - 2));
}

fn text() {
    let text = "aé€😀";
    let mut characters = text.chars();
    show("chars", &characters);
    characters.next();
    characters.next_back();
    show("chars walked", &characters);
    show("char indices", &text.char_indices());
    show("bytes", &text.bytes());
    show("split", &"a,b,c".split(','));
    show("split whitespace", &"a b".split_whitespace());
    show("lines", &"a\nb".lines());
    show("matches", &"abab".matches("ab"));
    let mut escaped = "a\n".escape_debug();
    show("escape debug", &escaped);
    escaped.next();
    escaped.next();
    show("escape debug walked", &escaped);
    let mut owned = String::from("héllo");
    show("drain", &owned.drain(1..4));
}

fn collections() {
    let map: HashMap<i32, i32> = (0..5).map(|key| (key, key)).collect();
    show("hash map", &map.iter());
    show("hash map keys", &map.keys());
    let set: HashSet<i32> = (0..5).collect();
    let other: HashSet<i32> = (3..9).collect();
    show("hash set", &set.iter());
    show("union", &set.union(&other));
    show("intersection", &set.intersection(&other));
    show("difference", &set.difference(&other));
    show("symmetric difference", &set.symmetric_difference(&other));
    let tree: BTreeMap<i32, i32> = (0..8).map(|key| (key, key)).collect();
    show("btree map", &tree.iter());
    show("btree range", &tree.range(2..5));
    let ordered: BTreeSet<i32> = (0..8).collect();
    show("btree set range", &ordered.range(1..));
    let deque: VecDeque<i32> = (0..4).collect();
    show("deque", &deque.iter());
}

fn adapters() {
    let values = [1, 2, 3, 4, 5, 6, 7, 8];
    show("map", &values.iter().map(|value| value * 2));
    show("filter", &values.iter().filter(|value| **value > 2));
    show(
        "filter map",
        &values
            .iter()
            .filter_map(|value| (*value as u32).checked_sub(3)),
    );
    show("take", &values.iter().take(3));
    show("take past", &values.iter().take(values.len() * 4));
    show("take of infinite", &(0..).take(5));
    show("skip", &values.iter().skip(3));
    show("skip past", &values.iter().skip(values.len() * 4));
    show("step by", &values.iter().step_by(3));
    show("chain", &values.iter().chain(values.iter()));
    show("chain of infinite", &(0..).chain(0..3));
    show("zip", &values.iter().zip(0..3));
    show("zip of infinite", &(0..).zip(5..));
    show("enumerate", &values.iter().enumerate());
    show("take while", &values.iter().take_while(|value| **value < 4));
    show("skip while", &values.iter().skip_while(|value| **value < 4));
    show("map while", &values.iter().map_while(|value| Some(*value)));
    show(
        "scan",
        &values.iter().scan(0, |total, value| {
            *total += value;
            Some(*total)
        }),
    );
    show("flat map", &values.iter().flat_map(|value| vec![*value; 2]));
    show(
        "flatten of arrays",
        &vec![[1, 2], [3, 4]].into_iter().flatten(),
    );
    show("cycle", &values.iter().cycle());
    show("cycle of empty", &Vec::<i32>::new().iter().cycle());
    show("rev", &values.iter().rev());
    show("fuse", &values.iter().fuse());
    show("inspect", &values.iter().inspect(|_| {}));
    let mut peekable = values.iter().peekable();
    peekable.peek();
    show("peekable peeked", &peekable);
    let mut flattened = vec![vec![1, 2, 3], vec![4]].into_iter().flatten();
    flattened.next();
    show("flatten walked", &flattened);
    let mut taken = values.iter().take_while(|value| **value < 2);
    taken.next();
    taken.next();
    show("take while done", &taken);
}

pub fn main() {
    sources();
    text();
    collections();
    adapters();
}
