//! Covers: fixtures::collections, fixtures::issue_collections, fixtures::collection_panics.
//! The everyday methods of each collection once: a vector's edits, sorts, searches, windows,
//! joins and concatenations (of borrowed parts, arrays and the crate's `Borrow<[T]>`, with a
//! `Deref<Target = str>` separator), text's iterators and searches, hash maps by entry, sets'
//! algebra, B-tree ends and ranges, a deque's rotations, heaps with `Reverse`, collections'
//! `Debug`, and autoderef through `Box` and `Rc`.

use std::borrow::Borrow;
use std::cmp::{Ordering, Reverse};
use std::collections::hash_map::{DefaultHasher, RandomState};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::BuildHasherDefault;
use std::ops::Deref;
use std::rc::Rc;

use crate::kit::Tick;

struct BorrowedPart([i32; 2]);

impl Borrow<[i32]> for BorrowedPart {
    fn borrow(&self) -> &[i32] {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Key {
    group: i32,
    item: i32,
}

struct Separator(String);

impl Deref for Separator {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug)]
struct Greeter {
    prefix: String,
}

impl Greeter {
    fn greet(&self, name: &str) -> String {
        format!("{} {name}", self.prefix)
    }
}

fn ordered<T: Ord>(left: &T, right: &T) -> Ordering {
    left.cmp(right)
}

fn partially_ordered<T: PartialOrd>(left: &T, right: &T) -> Option<Ordering> {
    left.partial_cmp(right)
}

fn joined<T: Borrow<[i32]>>(parts: &[T]) -> (Vec<i32>, Vec<i32>, Vec<i32>) {
    (parts.concat(), parts.join(&0), parts.join(&[7, 8][..]))
}

fn text_joined<T: Borrow<str>>(parts: &[T]) -> (String, String) {
    (parts.concat(), parts.join("/"))
}

fn increment_first(values: &mut [i32]) {
    values[0] += 1;
}

fn vectors() {
    let mut values = vec![1, 2];
    values.push(3);
    values.insert(1, 9);
    values.remove(0);
    values.swap_remove(1);
    values.extend([9, 9]);
    values.dedup();
    values.retain(|value| *value > 2);
    let mut more = vec![5, 1, 4, 2, 3];
    println!("{values:?} {:?}", more.pop());
    more.push(6);
    more.truncate(4);
    let drained: Vec<_> = more.drain(1..3).collect();
    more.extend([8, 7]);
    let tail = more.split_off(2);
    println!("{drained:?} {more:?} {tail:?}");
    let mut sorted = vec![3, 1, 2, 1];
    sorted.sort();
    sorted.sort_by(|left, right| right.cmp(left));
    let mut keyed = vec!["bbb", "a", "cc"];
    keyed.sort_by_key(|text| text.len());
    let mut unstable = vec![4, 2, 3, 1];
    unstable.sort_unstable();
    println!(
        "{sorted:?} {keyed:?} {unstable:?} {:?} {:?} {}",
        unstable.binary_search(&3),
        unstable.binary_search(&9),
        unstable.contains(&2)
    );
    println!(
        "{:?} {:?} {:?}",
        unstable.windows(2).collect::<Vec<_>>(),
        unstable.chunks(3).collect::<Vec<_>>(),
        unstable.split_at(2)
    );
    println!(
        "{:?} {:?}",
        [vec![1, 2], vec![3]].concat(),
        [vec![1, 2], vec![3]].join(&0)
    );
    println!(
        "{:?} {:?}",
        joined(&[vec![4, 5], vec![6]]),
        joined(&[BorrowedPart([1, 2]), BorrowedPart([3, 4])])
    );
    println!(
        "{:?} {:?} {:?}",
        text_joined(&[String::from("left"), String::from("right")]),
        [[1, 2], [3, 4]].join(&0),
        [[1, 2], [3, 4]].join(&[8, 9][..])
    );
    println!(
        "{}",
        ["ant", "bee", "cat"].join(&Separator(String::from("-")))
    );
    unstable.reverse();
    println!(
        "{:?} {:?} {:?} {:?}",
        unstable.first(),
        unstable.last(),
        unstable.get(2),
        unstable.iter().rev().copied().collect::<Vec<_>>()
    );
    println!("{:?} {:?}", vec![0u8; 5], vec![vec![0; 3]; 2]);
    let slice_source = std::hint::black_box(vec![0, 1, 2, 3]);
    let mut mutable_slice = vec![3, 2, 1];
    mutable_slice[..2].sort();
    let mut boxed_slice = vec![5, 4, 3].into_boxed_slice();
    increment_first(&mut boxed_slice);
    println!(
        "{:?} {mutable_slice:?} {boxed_slice:?} {:?}",
        &slice_source[1..3],
        slice_source.as_slice()[0]
    );
    println!(
        "{:?} {}",
        slice_source
            .iter()
            .map(|value| value * 2)
            .collect::<Vec<_>>(),
        slice_source.clone().len()
    );
}

fn text() {
    let source = "a🦀é";
    println!(
        "{} {:?} {:?}",
        source.chars().count(),
        source.chars().rev().collect::<String>(),
        source.char_indices().collect::<Vec<_>>()
    );
    println!(
        "{:?} {} {:?}",
        source.bytes().collect::<Vec<_>>(),
        source.len(),
        &source[1..5]
    );
    let text = "  red  blue\nred ".to_owned();
    println!(
        "{:?} {:?} {}",
        text.trim(),
        text.split_whitespace().collect::<Vec<_>>(),
        text.starts_with("  red")
    );
    println!(
        "{:?} {:?} {:?}",
        text.find("blue"),
        text.replace("red", "green"),
        "é".cmp("z")
    );
}

fn maps_and_sets() {
    println!(
        "{:?} {:?}",
        RandomState::new(),
        BuildHasherDefault::<DefaultHasher>::default()
    );
    {
        let mut map: BTreeMap<Tick, Tick> = Default::default();
        map.insert(Tick(1), Tick(10));
        let mut set: BTreeSet<Tick> = Default::default();
        set.insert(Tick(2));
        println!("defaults {} {}", map.len(), set.len());
    }
    let mut counts = HashMap::new();
    for word in "red blue red".split_whitespace() {
        *counts.entry(word.to_owned()).or_insert(0) += 1;
    }
    counts
        .entry("missing".to_owned())
        .and_modify(|count| *count += 1)
        .or_insert(0);
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort();
    println!("word counts {pairs:?}");
    let mut map = HashMap::from([("a", 1), ("b", 2)]);
    println!("{:?} {} {}", map.get("a"), map.contains_key("b"), map.len());
    println!("{:?}", map.remove("a"));
    let mut vectors: HashMap<&str, Vec<i32>> = HashMap::new();
    vectors.entry("x").or_default().push(3);
    let mut strings: HashMap<&str, String> = HashMap::new();
    strings.entry("text").or_default().push_str("hello");
    let mut numbers: HashMap<&str, i32> = HashMap::new();
    *numbers.entry("count").or_default() += 2;
    println!(
        "{:?} {:?} {:?}",
        vectors.get("x"),
        strings.get("text"),
        numbers.get("count")
    );
    let tuple_map = HashMap::from([((1, 2), "point")]);
    let struct_map = HashMap::from([(Key { group: 1, item: 2 }, "value")]);
    println!(
        "{:?} {:?}",
        tuple_map.get(&(1, 2)),
        struct_map.get(&Key { group: 1, item: 2 })
    );
    let sorted: BTreeMap<_, _> = HashMap::from([("b", 2), ("a", 1), ("c", 3)])
        .into_iter()
        .collect();
    println!("{sorted:?}");
    let left: HashSet<_> = [1, 2, 3].into_iter().collect();
    let right: HashSet<_> = [3, 4].into_iter().collect();
    let sorted_of = |values: Vec<i32>| {
        let mut values = values;
        values.sort();
        values
    };
    let intersection = sorted_of(left.intersection(&right).copied().collect());
    println!(
        "{:?} {intersection:?} {:?}",
        sorted_of(left.union(&right).copied().collect()),
        sorted_of(left.difference(&right).copied().collect())
    );
    println!(
        "{} {}",
        intersection.iter().all(|value| left.contains(value)),
        left.is_disjoint(&HashSet::from([8, 9]))
    );
    let tree_map = BTreeMap::from([(3, "c"), (1, "a"), (2, "b")]);
    println!(
        "{tree_map:?} {:?} {:?} {:?}",
        tree_map.range(2..=3).collect::<Vec<_>>(),
        tree_map.first_key_value(),
        tree_map.last_key_value()
    );
    let tree_set: BTreeSet<_> = [3, 1, 2].into_iter().collect();
    println!("{tree_set:?} {:?} {:?}", tree_set.first(), tree_set.last());
    let mut deque = VecDeque::from([1, 2, 3]);
    deque.push_front(0);
    deque.rotate_left(1);
    println!("{deque:?} {:?}", deque.pop_back());
    deque.make_contiguous().reverse();
    let later = VecDeque::from([1, 3]);
    println!(
        "{deque:?} {:?} {:?}",
        partially_ordered(&VecDeque::from([1, 2]), &later),
        ordered(&later, &VecDeque::from([1, 2]))
    );
    let mut heap = BinaryHeap::new();
    heap.extend([3, 1, 4]);
    let mut reversed = BinaryHeap::from([Reverse(3), Reverse(1), Reverse(4)]);
    println!("{:?} {:?} {:?}", heap.pop(), heap.pop(), reversed.pop());
    println!("{map:?} {:?} {tree_map:?} {deque:?}", HashSet::from([3]));
    let boxed = Box::new(Greeter {
        prefix: "boxed".to_owned(),
    });
    let shared = Rc::new(Greeter {
        prefix: "shared".to_owned(),
    });
    println!("{:?} {:?}", boxed.greet("Ada"), shared.greet("Lin"));
}

pub fn main() {
    vectors();
    text();
    maps_and_sets();
}

pub fn panic_case_index_out_of_bounds() {
    let values = [1, 2, 3];
    println!("{}", values[std::hint::black_box(5)]);
}

fn sized(length: usize) -> Vec<u32> {
    (0..length).map(|index| index as u32).collect()
}

pub fn panic_case_vec_index() {
    println!("{}", sized(3)[sized(5).len()]);
}

pub fn panic_case_remove() {
    sized(2).remove(sized(4).len());
}

pub fn panic_case_insert() {
    sized(2).insert(sized(3).len(), 9);
}

pub fn panic_case_swap_remove() {
    sized(2).swap_remove(sized(2).len());
}

pub fn panic_case_split_off() {
    let _rest = sized(2).split_off(sized(3).len());
}

pub fn panic_case_drain() {
    let _ = sized(3).drain(1..sized(5).len());
}

pub fn panic_case_slice_range() {
    let values = sized(4);
    println!("{:?}", &values[3..sized(2).len()]);
}

pub fn panic_case_deque_index() {
    let queue: VecDeque<u32> = sized(2).into_iter().collect();
    println!("{}", queue[sized(2).len()]);
}

pub fn panic_case_map_index() {
    let map = HashMap::from([("present".to_owned(), 1)]);
    println!("{}", map["absent"]);
}

pub fn panic_case_btree_index() {
    let map: BTreeMap<u32, u32> = sized(2).into_iter().map(|key| (key, key)).collect();
    println!("{}", map[&7]);
}

pub fn panic_case_chunks_zero() {
    for chunk in sized(4).chunks(sized(0).len()) {
        println!("{chunk:?}");
    }
}
