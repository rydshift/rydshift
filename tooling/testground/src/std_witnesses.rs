//! Covers: fixtures::std_borrowed_witnesses, fixtures::inout_objects.
//! Standard impls handed through generic bounds: `IntoIterator` of shared borrows of each
//! collection, `Extend` of collections, text and `()`, `Default` of unsized holders, `Deref` of
//! what lends a value, `Clone` of collections' iterators, an atomic ordering's `Hash`; and a
//! `&mut` of a runtime object or a slice handed to a function, through a bound and through
//! `&mut self` of a trait object, beside derived and written formatting impls.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::atomic::Ordering;

use crate::kit::Tick;

fn listed<I: IntoIterator>(values: I) -> Vec<I::Item> {
    values.into_iter().collect()
}

fn counted<I: IntoIterator>(values: I) -> usize {
    values.into_iter().count()
}

fn extended<T, C: Extend<T>>(mut collection: C, values: Vec<T>) -> C {
    collection.extend(values);
    collection
}

fn made<T: Default>() -> T {
    T::default()
}

fn cloned<T: Clone>(value: &T) -> T {
    value.clone()
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn read<T: Deref<Target = i32>>(lent: T) -> i32 {
    *lent * 10
}

fn sorted<T: Ord>(mut values: Vec<T>) -> Vec<T> {
    values.sort();
    values
}

fn witnesses() {
    let vector = vec![1, 2, 3];
    println!(
        "{:?} {:?} {:?}",
        listed(&vector),
        listed(&[4, 5]),
        listed(&vector[1..])
    );
    println!(
        "{:?} {:?} {:?}",
        listed(&Some(6)),
        listed(&None::<i32>),
        listed(&VecDeque::from([7, 8]))
    );
    let heap = BinaryHeap::from([3, 9, 1]);
    let tree = BTreeSet::from([2, 1]);
    let map = BTreeMap::from([(2, "b"), (1, "a")]);
    println!("{} {:?} {:?}", counted(&heap), listed(&tree), listed(&map));
    let hashed_set = HashSet::from([1, 2, 3]);
    let hashed_map = HashMap::from([(1, 'x'), (2, 'y')]);
    println!(
        "{:?} {:?}",
        sorted(listed(&hashed_set)),
        sorted(listed(&hashed_map))
    );
    let owned = vec![Tick(1), Tick(2)];
    println!("ticks {} still {}", counted(&owned), owned.len());
    let chars = extended(String::new(), vec!['a', 'b']);
    let borrowed_chars = extended(String::from("c"), vec![&'d']);
    let strs = extended(String::new(), vec!["ef", "g"]);
    let strings = extended(String::new(), vec![String::from("h"), String::from("ij")]);
    println!(
        "{chars} {} {borrowed_chars} {strs} {} {strings}",
        chars.capacity(),
        strs.capacity()
    );
    println!(
        "{:?} {:?}",
        extended(VecDeque::from([1]), vec![2, 3]),
        extended(BinaryHeap::new(), vec![2, 5, 1]).into_sorted_vec()
    );
    println!(
        "{:?} {:?}",
        extended(BTreeSet::from([3]), vec![1, 3]),
        extended(BTreeMap::new(), vec![(1, "a"), (1, "b")])
    );
    let set = extended(HashSet::from([Tick(10)]), vec![Tick(10)]);
    println!("hash set {}", set.len());
    drop(set);
    let map = extended(HashMap::from([(1, Tick(3))]), vec![(1, Tick(4))]);
    println!("hash map {:?}", map.get(&1));
    drop(map);
    let copies: Vec<i32> = extended(Vec::new(), vec![&1, &2]);
    extended((), vec![(), ()]);
    println!("copies {copies:?}");
    let boxed: Box<str> = made();
    let elements: Box<[i32]> = made();
    let shared: Rc<str> = made();
    let shared_elements: Rc<[u8]> = made();
    let none: [String; 0] = made();
    println!("empty {boxed:?} {elements:?} {shared:?} {shared_elements:?} {none:?}");
    let cell = RefCell::new(4);
    println!(
        "{} {} {}",
        read(cell.borrow()),
        read(cell.borrow_mut()),
        read(ManuallyDrop::new(6))
    );
    let mut heap = BinaryHeap::from([7, 3]);
    if let Some(greatest) = heap.peek_mut() {
        println!("peek {}", read(greatest));
    }
    let deque = VecDeque::from([1, 2]);
    let mut iterator = deque.iter();
    iterator.next();
    let into = BinaryHeap::from([String::from("a")]).into_iter();
    let tree = BTreeSet::from([1, 2, 3]);
    let mut walk = tree.iter();
    walk.next_back();
    println!(
        "{:?} {:?} {}",
        heap.into_sorted_vec(),
        cloned(&iterator).collect::<Vec<_>>(),
        cloned(&BinaryHeap::from([3]).iter()).count()
    );
    println!(
        "{:?} {:?} {:?}",
        cloned(&into).collect::<Vec<_>>(),
        cloned(&walk).collect::<Vec<_>>(),
        cloned(&tree.range(2..)).collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        cloned(&HashSet::from([5]).iter()).collect::<Vec<_>>()
    );
    println!(
        "ordering {}",
        hashed(&Ordering::Acquire) == hashed(&Ordering::Acquire)
    );
}

#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum Shape {
    #[default]
    Dot,
    Line(i32),
    Rectangle {
        width: u8,
        height: u8,
    },
}

struct Shown(u8);

impl fmt::Display for Shown {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "shown {}", self.0)
    }
}

struct Keyed(u8);

impl Hash for Keyed {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

trait Grow {
    fn grow(&mut self);
}

impl Grow for Vec<u8> {
    fn grow(&mut self) {
        self.push(9);
    }
}

trait Counter {
    fn bump(&mut self, by: u32);
    fn total(&self) -> u32;
}

struct Tally(u32);

impl Counter for Tally {
    fn bump(&mut self, by: u32) {
        self.0 += by;
    }

    fn total(&self) -> u32 {
        self.0
    }
}

fn push_one(values: &mut Vec<i32>) {
    values.push(1);
}

fn forward(values: &mut Vec<i32>) {
    push_one(values);
    values.push(2);
}

fn double(values: &mut [i32]) {
    for value in values.iter_mut() {
        *value *= 2;
    }
}

fn fill(map: &mut HashMap<u8, Vec<u8>>, key: u8) {
    map.entry(key).or_default().push(key);
}

fn grow_twice<G: Grow>(grown: &mut G) {
    grown.grow();
    grown.grow();
}

fn show<T: fmt::Debug>(value: &T) -> String {
    format!("{value:?}")
}

fn bump_object(counter: &mut dyn Counter) {
    counter.bump(2);
}

fn lent() {
    let mut values = vec![0];
    push_one(&mut values);
    forward(&mut values);
    println!("{values:?}");
    values = vec![7, 8];
    double(&mut values);
    let mut text = String::from("hi");
    text.push('!');
    println!("{} {text} {values:?}", Shown(4));
    let shapes = vec![
        Shape::Dot,
        Shape::Line(-3),
        Shape::Rectangle {
            width: 2,
            height: 5,
        },
    ];
    println!("{shapes:?} {:#?}", shapes.get(2));
    println!(
        "{} {:?} {}",
        show(&shapes),
        Shape::default(),
        shapes[1] < shapes[2]
    );
    let mut grown = vec![1u8];
    grow_twice(&mut grown);
    let mut map = HashMap::new();
    fill(&mut map, 4);
    fill(&mut map, 4);
    println!("{grown:?} {:?}", map.get(&4));
    let mut hasher = DefaultHasher::new();
    Keyed(3).hash(&mut hasher);
    let mut again = DefaultHasher::new();
    3u8.hash(&mut again);
    println!("{}", hasher.finish() == again.finish());
    let mut tally = Tally(1);
    bump_object(&mut tally);
    let mut boxed: Box<dyn Counter> = Box::new(Tally(10));
    boxed.bump(5);
    bump_object(&mut *boxed);
    let mut counters: Vec<Box<dyn Counter>> = vec![Box::new(Tally(0))];
    for counter in counters.iter_mut() {
        counter.bump(7);
    }
    println!(
        "{} {} {}",
        tally.total(),
        boxed.total(),
        counters[0].total()
    );
}

pub fn main() {
    witnesses();
    lent();
}
