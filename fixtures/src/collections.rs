use std::cmp::Reverse;
use std::collections::hash_map::{DefaultHasher, RandomState};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::BuildHasherDefault;
use std::ops::Deref;

struct BorrowedPart([i32; 2]);

impl std::borrow::Borrow<[i32]> for BorrowedPart {
    fn borrow(&self) -> &[i32] {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Key {
    pub group: i32,
    pub item: i32,
}

struct Separator(String);

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Dropped(i32);

impl Drop for Dropped {
    fn drop(&mut self) {
        println!("drop tree {}", self.0);
    }
}

impl Deref for Separator {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

fn ordered<T: Ord>(left: &T, right: &T) -> std::cmp::Ordering {
    left.cmp(right)
}

fn partially_ordered<T: PartialOrd>(left: &T, right: &T) -> Option<std::cmp::Ordering> {
    left.partial_cmp(right)
}

fn concatenated_borrowed<T: std::borrow::Borrow<[i32]>>(parts: &[T]) -> Vec<i32> {
    parts.concat()
}

fn joined_borrowed<T: std::borrow::Borrow<[i32]>>(parts: &[T]) -> Vec<i32> {
    parts.join(&0)
}

fn joined_slice_borrowed<T: std::borrow::Borrow<[i32]>>(parts: &[T]) -> Vec<i32> {
    parts.join(&[7, 8][..])
}

fn text_borrowed<T: std::borrow::Borrow<str>>(parts: &[T]) -> (String, String) {
    (parts.concat(), parts.join("/"))
}

pub fn panic_case_index_out_of_bounds() {
    let values = [1, 2, 3];
    let index = std::hint::black_box(5);
    println!("{}", values[index]);
}

pub fn vector_edits() -> Vec<i32> {
    let mut values = vec![1, 2];
    values.push(3);
    values.insert(1, 9);
    values.remove(0);
    values.swap_remove(1);
    values.push(9);
    values.push(9);
    values.dedup();
    values.retain(|value| *value > 2);
    values
}

pub fn word_counts(text: &str) -> Vec<(String, i32)> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
        .entry("missing".to_string())
        .and_modify(|count| *count += 1)
        .or_insert(0);
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort();
    pairs
}

fn increment_first(values: &mut [i32]) {
    values[0] += 1;
}

pub fn main() {
    println!("{:?}", RandomState::new());
    println!("{:?}", BuildHasherDefault::<DefaultHasher>::default());
    {
        let mut map: BTreeMap<Dropped, Dropped> = Default::default();
        map.insert(Dropped(1), Dropped(10));
        println!("default tree map {}", map.len());
    }
    {
        let mut set: BTreeSet<Dropped> = Default::default();
        set.insert(Dropped(2));
        println!("default tree set {}", set.len());
    }
    println!("vector_edits = {:?}", vector_edits());
    let mut values = vec![5, 1, 4, 2, 3];
    println!("pop = {:?}", values.pop());
    values.push(6);
    values.truncate(4);
    println!("truncate = {:?}", values);
    let drained: Vec<_> = values.drain(1..3).collect();
    println!("drain = {:?} remaining {:?}", drained, values);
    values.extend([8, 7]);
    let tail = values.split_off(2);
    println!("extend split = {:?} {:?}", values, tail);
    let mut sorted = vec![3, 1, 2, 1];
    sorted.sort();
    println!("sort = {:?}", sorted);
    sorted.sort_by(|left, right| right.cmp(left));
    println!("sort_by = {:?}", sorted);
    let mut keyed = vec!["bbb", "a", "cc"];
    keyed.sort_by_key(|text| text.len());
    println!("sort_by_key = {:?}", keyed);
    let mut unstable = vec![4, 2, 3, 1];
    unstable.sort_unstable();
    println!("sort_unstable = {:?}", unstable);
    println!(
        "binary_search = {:?} {:?}",
        unstable.binary_search(&3),
        unstable.binary_search(&9)
    );
    println!("contains = {:?}", unstable.contains(&2));
    println!("windows = {:?}", unstable.windows(2).collect::<Vec<_>>());
    println!("chunks = {:?}", unstable.chunks(3).collect::<Vec<_>>());
    println!("concat = {:?}", [vec![1, 2], vec![3]].concat());
    println!("join = {:?}", [vec![1, 2], vec![3]].join(&0));
    let borrowed_parts = [vec![4, 5], vec![6]];
    println!(
        "borrowed concat join = {:?} {:?}",
        concatenated_borrowed(&borrowed_parts),
        joined_borrowed(&borrowed_parts)
    );
    println!(
        "borrowed text = {:?}",
        text_borrowed(&[String::from("left"), String::from("right")])
    );
    println!("array join element = {:?}", [[1, 2], [3, 4]].join(&0));
    println!(
        "array join slice = {:?}",
        [[1, 2], [3, 4]].join(&[8, 9][..])
    );
    let borrowed_arrays = [BorrowedPart([1, 2]), BorrowedPart([3, 4])];
    println!(
        "custom borrowed join = {:?} {:?}",
        joined_borrowed(&borrowed_arrays),
        joined_slice_borrowed(&borrowed_arrays)
    );
    let separator = Separator(String::from("-"));
    println!("text join = {}", ["ant", "bee", "cat"].join(&separator));
    unstable.reverse();
    println!("reverse = {:?}", unstable);
    println!(
        "ends get rev = {:?} {:?} {:?} {:?}",
        unstable.first(),
        unstable.last(),
        unstable.get(2),
        unstable.iter().rev().copied().collect::<Vec<_>>()
    );
    println!("repeated vec = {:?}", vec![0u8; 5]);
    println!("nested vec = {:?}", vec![vec![0; 3]; 2]);
    let slice_source = std::hint::black_box(vec![0, 1, 2, 3]);
    println!("shared slice = {:?}", &slice_source[1..3]);
    let mut mutable_slice = vec![3, 2, 1];
    mutable_slice[..2].sort();
    println!("mutable slice = {:?}", mutable_slice);
    let mut boxed_slice = vec![5, 4, 3].into_boxed_slice();
    increment_first(&mut boxed_slice);
    println!("boxed mutable slice = {:?}", boxed_slice);
    println!("word counts = {:?}", word_counts("red blue red"));
    let mut map = HashMap::new();
    map.insert("a", 1);
    map.insert("b", 2);
    println!(
        "map lookup = {:?} {:?} {:?}",
        map.get("a"),
        map.contains_key("b"),
        map.len()
    );
    println!("map remove = {:?}", map.remove("a"));
    let mut default_map: HashMap<&str, Vec<i32>> = HashMap::new();
    default_map.entry("x").or_default().push(3);
    println!("or_default = {:?}", default_map.get("x"));
    let mut tuple_map = HashMap::new();
    tuple_map.insert((1, 2), "point");
    println!("tuple key = {:?}", tuple_map.get(&(1, 2)));
    let mut struct_map = HashMap::new();
    struct_map.insert(Key { group: 1, item: 2 }, "value");
    println!(
        "struct key = {:?}",
        struct_map.get(&Key { group: 1, item: 2 })
    );
    let left: HashSet<_> = [1, 2, 3].into_iter().collect();
    let right: HashSet<_> = [3, 4].into_iter().collect();
    let mut union: Vec<_> = left.union(&right).copied().collect();
    union.sort();
    println!("set union = {:?}", union);
    let mut intersection: Vec<_> = left.intersection(&right).copied().collect();
    intersection.sort();
    println!("set intersection = {:?}", intersection);
    let mut difference: Vec<_> = left.difference(&right).copied().collect();
    difference.sort();
    println!("set difference = {:?}", difference);
    println!(
        "set subset = {:?}",
        intersection.iter().all(|value| left.contains(value))
    );
    println!(
        "set disjoint = {:?}",
        left.is_disjoint(&HashSet::from([8, 9]))
    );
    let mut tree_map = BTreeMap::new();
    tree_map.insert(3, "c");
    tree_map.insert(1, "a");
    tree_map.insert(2, "b");
    println!("btree map = {:?}", tree_map);
    println!(
        "btree range = {:?}",
        tree_map.range(2..=3).collect::<Vec<_>>()
    );
    println!(
        "btree ends = {:?} {:?}",
        tree_map.first_key_value(),
        tree_map.last_key_value()
    );
    let tree_set: BTreeSet<_> = [3, 1, 2].into_iter().collect();
    println!(
        "btree set = {:?} {:?} {:?}",
        tree_set,
        tree_set.first(),
        tree_set.last()
    );
    let mut deque = VecDeque::from([1, 2, 3]);
    deque.push_front(0);
    deque.rotate_left(1);
    let popped_back = deque.pop_back();
    println!("deque = {:?} pop_back {:?}", deque, popped_back);
    deque.make_contiguous().reverse();
    println!("contiguous deque = {:?}", deque);
    let later_deque = VecDeque::from([1, 3]);
    println!(
        "deque order = {:?} {:?}",
        partially_ordered(&VecDeque::from([1, 2]), &later_deque),
        ordered(&later_deque, &VecDeque::from([1, 2]))
    );
    let mut heap = BinaryHeap::new();
    heap.extend([3, 1, 4]);
    println!("heap pops = {:?} {:?}", heap.pop(), heap.pop());
    let mut reverse_heap = BinaryHeap::new();
    reverse_heap.extend([Reverse(3), Reverse(1), Reverse(4)]);
    println!("reverse heap = {:?}", reverse_heap.pop());
    let debug_set = HashSet::from([3]);
    println!(
        "debug collections = {:?} {:?} {:?} {:?}",
        map, debug_set, tree_map, deque
    );
}
