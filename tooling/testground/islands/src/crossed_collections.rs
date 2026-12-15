//! Covers: fixtures_islands::island_sequences.
//! Every other collection of the standard library across an island's boundary, and what wraps a
//! value: deques, lists and heaps, maps and sets whose keys or hashers are the program's own,
//! ordered collections the program's own comparison orders, ranges that ran part of the way or
//! out, and tuples of more than eight fields. Each is the same collection on the other side: it
//! holds the same room, walks in the same order and asks the program's code as often.

use std::cell::Cell;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::num::{Saturating, Wrapping};
use std::ops::{Bound, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

thread_local! {
    /// How often the program compared or hashed a key of its own.
    static ASKED: Cell<u32> = const { Cell::new(0) };
}

fn asked() -> u32 {
    ASKED.replace(0)
}

fn count() {
    ASKED.set(ASKED.get().wrapping_add(1));
}

/// A key ordered backwards, and hashed by its remainder, each counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backwards(u32);

impl Ord for Backwards {
    fn cmp(&self, other: &Self) -> Ordering {
        count();
        other.0.cmp(&self.0)
    }
}

impl PartialOrd for Backwards {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for Backwards {
    fn hash<State: Hasher>(&self, state: &mut State) {
        count();
        state.write_u32(self.0 % 7);
    }
}

/// A hasher that adds what it is given, which no library provides.
#[derive(Default, Clone)]
pub struct Adding(u64);

impl Hasher for Adding {
    fn finish(&self) -> u64 {
        self.0.wrapping_mul(0x9e37_79b9_7f4a_7c15)
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.wrapping_mul(31).wrapping_add(u64::from(*byte));
        }
    }
}

/// What makes hashers that start from a seed.
#[derive(Clone, Debug)]
pub struct Seeded {
    seed: u64,
}

impl BuildHasher for Seeded {
    type Hasher = Adding;

    fn build_hasher(&self) -> Adding {
        Adding(self.seed)
    }
}

type Added<Key, Value> = HashMap<Key, Value, BuildHasherDefault<Adding>>;

fn turned(mut queue: VecDeque<u32>) -> VecDeque<u32> {
    set_aside!();
    queue.rotate_left(2);
    queue.push_back(90);
    queue
}

fn slices(queue: &VecDeque<u32>) -> (Vec<u32>, Vec<u32>) {
    set_aside!();
    let (front, back) = queue.as_slices();
    (front.to_vec(), back.to_vec())
}

fn consumed(queue: &mut VecDeque<String>) -> Option<String> {
    set_aside!();
    queue.push_back("last".to_owned());
    queue.pop_front()
}

fn spliced(mut list: LinkedList<String>, other: &LinkedList<String>) -> LinkedList<String> {
    set_aside!();
    let mut tail = list.split_off(1);
    list.extend(other.iter().cloned());
    list.append(&mut tail);
    list
}

fn pushed(mut heap: BinaryHeap<Reverse<u32>>, value: u32) -> BinaryHeap<Reverse<u32>> {
    set_aside!();
    heap.push(Reverse(value));
    heap
}

/// The program's own order, asked of the island through no proxy: the heap is only held.
fn held(heap: BinaryHeap<Backwards>) -> BinaryHeap<Backwards> {
    set_aside!();
    heap
}

fn kept_order(map: &BTreeMap<Backwards, String>) -> Vec<u32> {
    set_aside!();
    map.keys().map(|key| key.0).collect()
}

fn handed_back(map: BTreeMap<Backwards, String>) -> BTreeMap<Backwards, String> {
    set_aside!();
    map
}

fn set_back(set: BTreeSet<Backwards>) -> BTreeSet<Backwards> {
    set_aside!();
    set
}

/// The keys of `map` in the order the island walks them, which its hashes decide.
fn walked(map: &Added<u32, u8>) -> Vec<u32> {
    set_aside!();
    map.keys().copied().collect()
}

/// A map the island fills with `count` keys and takes every third out of.
fn filled(count: u32) -> Added<u32, u8> {
    set_aside!();
    let mut map = Added::default();
    for key in 0..count {
        map.insert(key, 1);
    }
    for key in (0..count).step_by(3) {
        map.remove(&key);
    }
    map
}

fn seeded(map: HashMap<Backwards, u8, Seeded>) -> HashMap<Backwards, u8, Seeded> {
    set_aside!();
    map
}

fn found(map: &mut HashMap<Backwards, u8, Seeded>, key: u32) -> Option<u8> {
    set_aside!();
    map.insert(Backwards(key), 99)
}

fn seeded_set(set: &HashSet<Backwards, Seeded>) -> Vec<u32> {
    set_aside!();
    set.iter().map(|key| key.0).collect()
}

fn advanced(mut range: RangeInclusive<u8>) -> (Option<u8>, RangeInclusive<u8>) {
    set_aside!();
    let next = range.next_back();
    (next, range)
}

type Ranges = (
    RangeFrom<u16>,
    RangeTo<char>,
    RangeToInclusive<i8>,
    RangeFull,
);

fn ranges(given: Ranges) -> Ranges {
    set_aside!();
    let (from, to, through, full) = given;
    (from.start.saturating_add(1).., to, through, full)
}

fn flipped(bound: Bound<String>) -> Bound<String> {
    set_aside!();
    match bound {
        Bound::Included(end) => Bound::Excluded(end),
        Bound::Excluded(_) => Bound::Unbounded,
        Bound::Unbounded => Bound::Included("none".to_owned()),
    }
}

fn wrapped(value: Wrapping<u8>, capped: Saturating<i16>) -> (Wrapping<u8>, Saturating<i16>) {
    set_aside!();
    (value + Wrapping(200), capped - Saturating(30_000))
}

type Nine = (u8, i16, char, bool, String, u64, f32, (), Vec<u8>);

fn long(given: Nine) -> (Nine, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8) {
    set_aside!();
    (given, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11)
}

/// A value of the program's holds each, and crosses with them.
#[derive(Debug, Default, Clone)]
pub struct Stock {
    queue: VecDeque<(u8, String)>,
    ranks: BinaryHeap<u32>,
    by_name: Added<String, LinkedList<u16>>,
    priorities: BTreeMap<Reverse<u32>, BTreeSet<String>>,
}

fn restocked(mut stock: Stock) -> Stock {
    set_aside!();
    stock.queue.push_front((0, "first".to_owned()));
    stock.ranks.push(50);
    stock
        .by_name
        .entry("shelf".to_owned())
        .or_default()
        .push_back(7);
    stock
        .priorities
        .entry(Reverse(9))
        .or_default()
        .insert("nine".to_owned());
    stock
}

/// A value that stays in the island, for its pointer.
pub struct Kept {
    held: *const u8,
    number: u32,
}

impl Kept {
    pub fn new(number: u32) -> Kept {
        Kept {
            held: std::ptr::null(),
            number,
        }
    }

    pub fn number(&self) -> u32 {
        if self.held.is_null() { self.number } else { 0 }
    }
}

/// Values the island keeps, in each collection by their handles.
fn kept(count: u32) -> (VecDeque<Kept>, LinkedList<Kept>, Added<u8, Kept>) {
    let queue = (0..count).map(Kept::new).collect();
    let list = (10..10 + count).map(Kept::new).collect();
    let map = (0_u8..).zip((20..20 + count).map(Kept::new)).collect();
    (queue, list, map)
}

fn total(queue: VecDeque<Kept>, list: LinkedList<Kept>) -> u32 {
    queue
        .iter()
        .chain(list.iter())
        .map(Kept::number)
        .fold(0, u32::wrapping_add)
}

fn deques() {
    let mut queue = VecDeque::with_capacity(6);
    queue.extend([1, 2, 3, 4]);
    queue.pop_front();
    queue.push_back(5);
    queue.push_back(6);
    queue.push_back(7);
    println!("{:?} {:?}", slices(&queue), queue.as_slices());
    let queue = turned(queue);
    println!("{queue:?} {:?} {}", queue.as_slices(), queue.capacity());
    let mut names = VecDeque::from(["a".to_owned(), "b".to_owned()]);
    println!("{:?} {names:?}", consumed(&mut names));
    let mut units = VecDeque::from([(), (), ()]);
    units.pop_front();
    println!("{}", unit_count(&units));
}

fn unit_count(units: &VecDeque<()>) -> usize {
    set_aside!();
    units.len()
}

fn lists_and_heaps() {
    let list = LinkedList::from(["one".to_owned(), "four".to_owned()]);
    let other = LinkedList::from(["two".to_owned(), "three".to_owned()]);
    println!("{:?}", spliced(list, &other));
    let mut heap = BinaryHeap::with_capacity(10);
    heap.extend([5, 1, 8, 3].map(Reverse));
    let mut heap = pushed(heap, 2);
    println!("{heap:?} {}", heap.capacity());
    while let Some(Reverse(value)) = heap.pop() {
        print!("{value} ");
    }
    println!();
    let mut own: BinaryHeap<Backwards> = [4, 9, 2].map(Backwards).into_iter().collect();
    own = held(own);
    asked();
    own.push(Backwards(1));
    println!("{:?} {:?} {}", own.peek(), own, asked());
}

fn ordered_by_the_program() {
    let mut map: BTreeMap<Backwards, String> = BTreeMap::new();
    for index in 0..60_u32 {
        map.insert(Backwards(index.wrapping_mul(17) % 60), format!("{index}"));
    }
    asked();
    let walked = kept_order(&map);
    println!("{:?} {}", walked.get(..5), asked());
    let before: Vec<u32> = (0..60)
        .map(|key| {
            map.get(&Backwards(key));
            asked()
        })
        .collect();
    let map = handed_back(map);
    println!("{}", asked());
    let after: Vec<u32> = (0..60)
        .map(|key| {
            map.get(&Backwards(key));
            asked()
        })
        .collect();
    println!("{} {before:?}", before == after);
    let mut set = set_back([3, 1, 2].map(Backwards).into_iter().collect());
    println!("{} {set:?}", set.insert(Backwards(5)));
    println!("{:?}", handed_back(BTreeMap::new()));
}

fn hashed_by_the_program() {
    let mut map = filled(20);
    println!("{map:?} {}", map.capacity());
    println!(
        "{}",
        walked(&map) == map.keys().copied().collect::<Vec<_>>()
    );
    map.insert(100, 2);
    map.remove(&4);
    println!("{:?} {} {}", walked(&map), map.len(), map.capacity());
    let mut own = HashMap::with_capacity_and_hasher(20, Seeded { seed: 3 });
    for key in 0..9 {
        own.insert(Backwards(key), 0_u8);
    }
    asked();
    let mut own = seeded(own);
    println!("{} {:?} {}", asked(), own.hasher(), own.capacity());
    println!("{own:?}");
    println!("{:?} {:?}", own.get(&Backwards(8)), asked());
    println!("{:?} {:?}", found(&mut own, 8), own.get(&Backwards(8)));
    let set: HashSet<Backwards, Seeded> = {
        let mut set = HashSet::with_hasher(Seeded { seed: 1 });
        set.extend([5, 12, 1].map(Backwards));
        set
    };
    println!(
        "{}",
        seeded_set(&set) == set.iter().map(|key| key.0).collect::<Vec<_>>()
    );
    let empty = seeded(HashMap::with_hasher(Seeded { seed: 0 }));
    println!("{empty:?} {}", empty.capacity());
}

fn ranges_and_wrappers() {
    let (last, range) = advanced(3..=5);
    println!("{last:?} {range:?} {}", range.contains(&5));
    // It runs out at the one end it has, which its ends do not say.
    let (only, range) = advanced(255..=255);
    println!("{only:?} {range:?} {}", range.is_empty());
    let (none, range) = advanced(range);
    println!("{none:?} {range:?}");
    println!("{:?}", ranges((3.., ..'x', ..=-4, ..)));
    println!(
        "{:?} {:?} {:?}",
        flipped(Bound::Included("end".to_owned())),
        flipped(Bound::Excluded("end".to_owned())),
        flipped(Bound::Unbounded)
    );
    println!("{:?}", wrapped(Wrapping(100), Saturating(-20_000)));
    println!(
        "{:?}",
        long((1, -2, 'c', true, "four".to_owned(), 5, 6.5, (), vec![7, 8]))
    );
}

pub fn main() {
    deques();
    lists_and_heaps();
    ordered_by_the_program();
    hashed_by_the_program();
    ranges_and_wrappers();
    let stock = restocked(Stock::default());
    println!("{stock:?}");
    println!("{:?}", restocked(stock.clone()));
    let (queue, list, map) = kept(3);
    println!(
        "{:?}",
        map.get(&1)
            .map(Kept::number)
            .into_iter()
            .collect::<Vec<_>>()
    );
    println!("{}", total(queue, list));
}
