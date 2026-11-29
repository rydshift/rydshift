//! A closure that owns a value with a destructor, handed to each standard function that takes
//! one and is no iterator's or option's method: the library drops it as the call returns,
//! called or not, and as a panic unwinds out of it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

/// A value a closure owns, which says when it is dropped.
struct Held(&'static str);

impl Drop for Held {
    fn drop(&mut self) {
        println!("drop held {}", self.0);
    }
}

fn entries() {
    let mut tree = BTreeMap::new();
    let held = Held("tree or_insert_with");
    tree.entry(1).or_insert_with(move || {
        let _ = &held;
        10
    });
    let held = Held("tree or_insert_with uncalled");
    tree.entry(1).or_insert_with(move || {
        let _ = &held;
        20
    });
    let held = Held("tree or_insert_with_key");
    tree.entry(2).or_insert_with_key(move |key| {
        let _ = &held;
        key * 10
    });
    let held = Held("tree and_modify");
    tree.entry(1).and_modify(move |value| {
        let _ = &held;
        *value += 1;
    });
    let held = Held("tree and_modify uncalled");
    tree.entry(3).and_modify(move |value| {
        let _ = &held;
        *value += 1;
    });
    println!("tree {tree:?}");
    let mut map = HashMap::new();
    let held = Held("map or_insert_with_key");
    map.entry(1).or_insert_with_key(move |key| {
        let _ = &held;
        key * 10
    });
    let held = Held("map and_modify");
    map.entry(1).and_modify(move |value| {
        let _ = &held;
        *value += 1;
    });
    println!("map {map:?}");
}

fn retains() {
    let mut deque = VecDeque::from([1, 2, 3]);
    let held = Held("deque retain");
    deque.retain(move |value| {
        let _ = &held;
        value % 2 == 1
    });
    println!("deque {deque:?}");
    let mut heap = BinaryHeap::from([1, 2, 3]);
    let held = Held("heap retain");
    heap.retain(move |value| {
        let _ = &held;
        value % 2 == 1
    });
    println!("heap {}", heap.len());
    let mut tree = BTreeMap::from([(1, 1), (2, 2)]);
    let held = Held("tree retain");
    tree.retain(move |key, _| {
        let _ = &held;
        key % 2 == 1
    });
    println!("tree {tree:?}");
    let mut set = BTreeSet::from([1, 2]);
    let held = Held("tree set retain");
    set.retain(move |key| {
        let _ = &held;
        key % 2 == 1
    });
    println!("tree set {set:?}");
    let mut map = HashMap::from([(1, 1)]);
    let held = Held("map retain");
    map.retain(move |key, _| {
        let _ = &held;
        key % 2 == 1
    });
    println!("map {map:?}");
    let mut set = HashSet::from([1]);
    let held = Held("hash set retain");
    set.retain(move |key| {
        let _ = &held;
        key % 2 == 1
    });
    println!("hash set {set:?}");
    let mut values = vec![1, 2];
    let held = Held("vec resize_with");
    values.resize_with(4, move || {
        let _ = &held;
        0
    });
    println!("vec {values:?}");
}

fn cells_and_slices() {
    let cell = RefCell::new(1);
    let held = Held("replace_with");
    let old = cell.replace_with(move |value| {
        let _ = &held;
        *value + 1
    });
    println!("replace_with gave {old}, holds {}", cell.borrow());
    let pairs = RefCell::new((1, 2));
    let held = Held("Ref::map");
    let first = std::cell::Ref::map(pairs.borrow(), move |pair| {
        let _ = &held;
        &pair.0
    });
    println!("Ref::map gave {}", *first);
    drop(first);
    let held = Held("RefMut::map");
    let mut second = std::cell::RefMut::map(pairs.borrow_mut(), move |pair| {
        let _ = &held;
        &mut pair.1
    });
    *second += 1;
    drop(second);
    println!("pairs {:?}", pairs.borrow());
    let sorted = [1, 3, 5, 7];
    let held = Held("binary_search_by");
    let found = sorted.binary_search_by(move |value| {
        let _ = &held;
        value.cmp(&5)
    });
    println!("binary_search_by gave {found:?}");
    let held = Held("binary_search_by_key");
    let found = sorted.binary_search_by_key(&6, move |value| {
        let _ = &held;
        *value
    });
    println!("binary_search_by_key gave {found:?}");
    let mut filled = [0; 3];
    let held = Held("fill_with");
    let mut next = 0;
    filled.fill_with(move || {
        let _ = &held;
        next += 1;
        next
    });
    println!("fill_with gave {filled:?}");
    let held = Held("from_fn");
    let made: [usize; 3] = std::array::from_fn(move |index| {
        let _ = &held;
        index * 2
    });
    println!("from_fn gave {made:?}");
    let held = Held("array map");
    let mapped = [1, 2, 3].map(move |value| {
        let _ = &held;
        value + 1
    });
    println!("map gave {mapped:?}");
}

fn text() {
    let held = Held("str find");
    let found = "a1b".find(move |character: char| {
        let _ = &held;
        character.is_ascii_digit()
    });
    println!("find gave {found:?}");
    let held = Held("str split");
    let parts: Vec<&str> = "a1b2c"
        .split(move |character: char| {
            let _ = &held;
            character.is_ascii_digit()
        })
        .collect();
    println!("split gave {parts:?}");
    let held = Held("str trim_matches");
    let trimmed = "11a11".trim_matches(move |character: char| {
        let _ = &held;
        character == '1'
    });
    println!("trim_matches gave {trimmed}");
}

pub fn main() {
    entries();
    retains();
    cells_and_slices();
    text();
}

pub fn panic_case_tree_or_insert_with_panics() {
    let mut tree: BTreeMap<i32, i32> = BTreeMap::new();
    let held = Held("tree or_insert_with panicking");
    tree.entry(1).or_insert_with(move || {
        let _ = &held;
        panic!("or_insert_with panics")
    });
}

pub fn panic_case_and_modify_panics() {
    let mut tree = BTreeMap::from([(1, 1)]);
    let held = Held("tree and_modify panicking");
    tree.entry(1).and_modify(move |_| {
        let _ = &held;
        panic!("and_modify panics")
    });
}

pub fn panic_case_replace_with_panics() {
    let cell = RefCell::new(1);
    let held = Held("replace_with panicking");
    cell.replace_with(move |_| {
        let _ = &held;
        panic!("replace_with panics")
    });
}

pub fn panic_case_binary_search_by_panics() {
    let held = Held("binary_search_by panicking");
    let _ = [1, 2, 3].binary_search_by(move |_| {
        let _ = &held;
        panic!("binary_search_by panics")
    });
}

pub fn panic_case_from_fn_panics() {
    let held = Held("from_fn panicking");
    let _made: [usize; 3] = std::array::from_fn(move |index| {
        let _ = &held;
        if index == 1 {
            panic!("from_fn panics");
        }
        index
    });
}

pub fn panic_case_str_split_panics() {
    let held = Held("str split panicking");
    let _parts: Vec<&str> = "ab"
        .split(move |_: char| -> bool {
            let _ = &held;
            panic!("split panics")
        })
        .collect();
}

pub fn panic_case_deque_retain_panics() {
    let mut deque = VecDeque::from([1, 2]);
    let held = Held("deque retain panicking");
    deque.retain(move |_| {
        let _ = &held;
        panic!("deque retain panics")
    });
}
