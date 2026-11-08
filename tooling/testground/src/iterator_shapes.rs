//! Covers: fixtures::iterator_consumers_rest, fixtures::size_hints, fixtures::iterator_splices.
//! What iterators compute and say: the rest of the consumers and adapters in Rust's order
//! (`try_fold`, `reduce`, `rposition`, `find_map`, `partition`, `unzip`, grouping by `next_if`,
//! extremes through a bound); the size hint of every source, text iterator, collection iterator
//! and adapter, before and while walked; and `Vec::splice` of any iterator, filling by its hint
//! as Rust's does, its capacity grown as Rust's `move_tail` grows it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use crate::kit::Tick;

fn extremes<T: Ord + Copy>(values: &[T]) -> (Option<T>, Option<&T>, Option<T>) {
    (
        values.iter().copied().max(),
        values.iter().min(),
        values.iter().cloned().min(),
    )
}

fn consumers() {
    let values = [3, 1, 4, 1, 5, 9, 2, 6];
    println!(
        "fold {}",
        values.iter().fold(0, |sum, value| sum * 2 + value)
    );
    let checked: Option<u8> = values
        .iter()
        .try_fold(0u8, |sum, value| sum.checked_add(*value as u8 * 20));
    println!(
        "try_fold {checked:?} reduce {:?}",
        values.iter().copied().reduce(|left, right| left.max(right))
    );
    println!(
        "position {:?} {:?}",
        values.iter().position(|value| *value == 1),
        values.iter().rposition(|value| *value == 1)
    );
    println!(
        "find_map {:?}",
        values
            .iter()
            .find_map(|value| (*value > 4).then(|| value * 10))
    );
    println!(
        "{:?} {:?}",
        values.iter().max_by_key(|value| *value % 5),
        values
            .iter()
            .min_by(|left, right| (*left % 3).cmp(&(*right % 3)))
    );
    println!(
        "{:?} {:?} {}",
        values.iter().last(),
        values.iter().filter(|value| **value > 1).nth(3),
        values.iter().filter(|value| **value > 2).count()
    );
    let mut visited = Vec::new();
    let all = values.iter().all(|value| {
        visited.push(*value);
        *value < 5
    });
    println!(
        "product {} all {all} after {visited:?}",
        values.iter().take(4).product::<i32>()
    );
    let (even, odd): (Vec<i32>, Vec<i32>) = values.iter().partition(|value| *value % 2 == 0);
    let (left, right): (Vec<i32>, Vec<char>) = values
        .iter()
        .take(3)
        .map(|value| (*value, (b'a' + *value as u8) as char))
        .unzip();
    println!("partition {even:?} {odd:?} unzip {left:?} {right:?}");
    let running: Vec<i32> = values
        .iter()
        .scan(0, |total, value| {
            *total += value;
            (*total < 20).then_some(*total)
        })
        .collect();
    let taken: Vec<&i32> = values.iter().take_while(|value| **value < 5).collect();
    let skipped: Vec<&i32> = values.iter().skip_while(|value| **value < 5).collect();
    println!(
        "{running:?} {taken:?} {skipped:?} {:?}",
        values.iter().step_by(3).collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        values
            .iter()
            .take(2)
            .chain(values.iter().rev().take(2))
            .zip("wxyz".chars())
            .collect::<Vec<_>>()
    );
    let mut peeking = values.iter().peekable();
    let mut groups = Vec::new();
    while let Some(value) = peeking.next() {
        let mut group = vec![*value];
        while let Some(next) = peeking.next_if(|next| **next > *value) {
            group.push(*next);
        }
        groups.push(group);
    }
    println!(
        "peekable {groups:?} {:?} {:?}",
        values.iter().min(),
        values.iter().max()
    );
    println!(
        "{} {:?}",
        Vec::<u64>::new().into_iter().sum::<u64>(),
        values.iter().rev().enumerate().take(2).collect::<Vec<_>>()
    );
    println!(
        "generic {:?} {:?}",
        extremes(&values),
        extremes::<char>(&[])
    );
}

fn show<I: Iterator>(label: &str, iterator: &I) {
    println!("{label}: {:?}", iterator.size_hint());
}

fn hints() {
    let values = [1, 2, 3, 4, 5, 6, 7, 8];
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
    show(
        "btree set range",
        &(0..8).collect::<BTreeSet<i32>>().range(1..),
    );
    show("deque", &(0..4).collect::<VecDeque<i32>>().iter());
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

/// Gives `left` values, saying so, and a hint of its own.
struct Hinted {
    left: i32,
    hint: usize,
}

impl Iterator for Hinted {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        println!("next {}", self.left);
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some(self.left * 10)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        println!("size_hint {}", self.hint);
        (self.hint, None)
    }
}

fn splices() {
    let mut values = vec![1, 2, 3, 4, 5];
    let spliced = values.splice(1..3, Hinted { left: 4, hint: 1 });
    println!("made");
    let taken: Vec<i32> = spliced.collect();
    println!("{taken:?} {values:?} {}", values.capacity());
    let mut exact = vec![1, 2, 3, 4, 5];
    exact.splice(1..2, Hinted { left: 5, hint: 5 });
    let mut shorter = vec![1, 2, 3, 4, 5];
    shorter.splice(0..4, Hinted { left: 2, hint: 0 });
    let mut at_end = vec![1, 2, 3];
    at_end.splice(3.., Hinted { left: 3, hint: 0 });
    println!(
        "{exact:?} {} {shorter:?} {} {at_end:?} {}",
        exact.capacity(),
        shorter.capacity(),
        at_end.capacity()
    );
    let mut values = vec![1, 2, 3];
    let mut spliced = values.splice(1..2, [7, 8, 9, 10]);
    println!("{:?}", spliced.next());
    drop(spliced);
    let mut more = Vec::with_capacity(10);
    more.extend([1, 2, 3]);
    let replaced: Vec<i32> = more.splice(.., vec![4, 5]).collect();
    println!(
        "{values:?} {} {replaced:?} {more:?} {}",
        values.capacity(),
        more.capacity()
    );
    let mut ticks = vec![Tick(1), Tick(2), Tick(3)];
    let mut spliced = ticks.splice(0..2, [Tick(4)]);
    let first = spliced.next();
    drop(spliced);
    println!("spliced after {:?}", first.as_ref().map(|tick| tick.0));
    drop(first);
    let mut mapped = vec![1, 2, 3, 4];
    let source = [5, 6, 7];
    mapped.splice(
        1..3,
        source
            .iter()
            .map(|value| value * 2)
            .filter(|value| *value > 10),
    );
    println!("{mapped:?} {}", mapped.capacity());
}

pub fn main() {
    consumers();
    hints();
    splices();
}

/// A replacement that panics part way leaves those placed, and drops the rest of the vector.
pub fn panic_case_splice_replacement() {
    let mut ticks = vec![Tick(1), Tick(2), Tick(3)];
    let mut made = 10;
    ticks.splice(
        0..1,
        std::iter::from_fn(|| {
            made += 1;
            assert!(made < 13, "replacement {made}");
            Some(Tick(made))
        }),
    );
}
