//! Standard impls handed through generic bounds: `IntoIterator` of shared borrows of
//! collections, `Extend` of collections, text and `()`, `Default` of what no bound of the
//! element's makes, `Deref` of what lends a value, `Clone` of collections' iterators, and an
//! atomic ordering's derives.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::atomic::Ordering;

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Loud(u8);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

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

fn borrowed() {
    let vector = vec![1, 2, 3];
    let array = [4, 5];
    println!("vector {:?}", listed(&vector));
    println!("array {:?}", listed(&array));
    println!("slice {:?}", listed(&vector[1..]));
    println!("option {:?} {:?}", listed(&Some(6)), listed(&None::<i32>));
    let deque = VecDeque::from([7, 8]);
    println!("deque {:?}", listed(&deque));
    let heap = BinaryHeap::from([3, 9, 1]);
    println!("heap {}", counted(&heap));
    let tree = BTreeSet::from([2, 1]);
    println!("tree set {:?}", listed(&tree));
    let map = BTreeMap::from([(2, "b"), (1, "a")]);
    println!("tree map {:?}", listed(&map));
    let hashed_set = HashSet::from([1, 2, 3]);
    let mut seen = listed(&hashed_set);
    seen.sort();
    println!("hash set {seen:?}");
    let hashed_map = HashMap::from([(1, 'x'), (2, 'y')]);
    let mut pairs = listed(&hashed_map);
    pairs.sort();
    println!("hash map {pairs:?}");
    let owned = vec![Loud(1), Loud(2)];
    println!("loud {}", counted(&owned));
    println!("still {}", owned.len());
}

fn extensions() {
    let text = extended(String::new(), vec!['a', 'b']);
    println!("chars {text} {}", text.capacity());
    let text = extended(String::from("c"), vec![&'d']);
    println!("borrowed chars {text}");
    let text = extended(String::new(), vec!["ef", "g"]);
    println!("strs {text} {}", text.capacity());
    let text = extended(String::new(), vec![String::from("h"), String::from("ij")]);
    println!("strings {text}");
    let deque = extended(VecDeque::from([1]), vec![2, 3]);
    println!("deque {deque:?}");
    let heap = extended(BinaryHeap::new(), vec![2, 5, 1]);
    println!("heap {:?}", heap.into_sorted_vec());
    let tree = extended(BTreeSet::from([3]), vec![1, 3]);
    println!("tree set {tree:?}");
    let map = extended(BTreeMap::new(), vec![(1, "a"), (1, "b")]);
    println!("tree map {map:?}");
    let set = extended(HashSet::from([Loud(1)]), vec![Loud(1)]);
    println!("hash set {}", set.len());
    drop(set);
    let map = extended(HashMap::from([(1, Loud(3))]), vec![(1, Loud(4))]);
    println!("hash map {:?}", map.get(&1));
    drop(map);
    let copies: Vec<i32> = extended(Vec::new(), vec![&1, &2]);
    println!("copies {copies:?}");
    extended((), vec![(), ()]);
    println!("units");
}

fn defaults() {
    let boxed: Box<str> = made();
    let elements: Box<[i32]> = made();
    let shared: Rc<str> = made();
    let shared_elements: Rc<[u8]> = made();
    let none: [String; 0] = made();
    println!("empty {boxed:?} {elements:?} {shared:?} {shared_elements:?} {none:?}");
}

fn read<T: Deref<Target = i32>>(lent: T) -> i32 {
    *lent * 10
}

fn dereferenced() {
    let cell = RefCell::new(4);
    println!("ref {}", read(cell.borrow()));
    println!("ref mut {}", read(cell.borrow_mut()));
    println!("manually {}", read(ManuallyDrop::new(6)));
    let mut heap = BinaryHeap::from([7, 3]);
    if let Some(greatest) = heap.peek_mut() {
        println!("peek {}", read(greatest));
    }
    println!("heap after {:?}", heap.into_sorted_vec());
}

fn iterator_clones() {
    let deque = VecDeque::from([1, 2]);
    let mut iterator = deque.iter();
    iterator.next();
    println!("deque {:?}", cloned(&iterator).collect::<Vec<_>>());
    let heap = BinaryHeap::from([3]);
    println!("heap {}", cloned(&heap.iter()).count());
    let owned = BinaryHeap::from([String::from("a")]);
    let into = owned.into_iter();
    println!("heap into {:?}", cloned(&into).collect::<Vec<_>>());
    drop(into);
    let tree = BTreeSet::from([1, 2, 3]);
    let mut walk = tree.iter();
    walk.next_back();
    println!("tree {:?}", cloned(&walk).collect::<Vec<_>>());
    println!(
        "tree range {:?}",
        cloned(&tree.range(2..)).collect::<Vec<_>>()
    );
    let set = HashSet::from([5]);
    println!("hash set {:?}", cloned(&set.iter()).collect::<Vec<_>>());
}

fn ordering() {
    let ordering = Ordering::Acquire;
    println!(
        "ordering {} {}",
        hashed(&ordering),
        hashed(&ordering) == hashed(&Ordering::Acquire)
    );
}

pub fn main() {
    borrowed();
    extensions();
    defaults();
    dereferenced();
    iterator_clones();
    ordering();
}
