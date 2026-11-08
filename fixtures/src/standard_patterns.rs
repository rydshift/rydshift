//! Patterns over the standard library's values: a map's entry matched by its variants, the
//! rest of an array bound by mutable reference, and deref patterns.

use core::panicking::AssertKind;
use std::collections::btree_map::Entry as TreeEntry;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};
use std::ops::{Deref, DerefMut, DerefPure, RangeFull};
use std::rc::Rc;

/// A key that says when it is dropped.
#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone)]
struct Key(&'static str);

impl Drop for Key {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn tally(words: &[&'static str]) -> Vec<(&'static str, usize)> {
    let mut counts: HashMap<&'static str, usize> = HashMap::new();
    for word in words {
        match counts.entry(word) {
            Entry::Occupied(mut occupied) => *occupied.get_mut() += 1,
            Entry::Vacant(vacant) => {
                vacant.insert(1);
            }
        }
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort();
    sorted
}

fn hash_entries() {
    let mut map: HashMap<Key, String> = HashMap::new();
    map.insert(Key("kept"), String::from("first"));
    if let Entry::Occupied(occupied) = map.entry(Key("kept")) {
        println!("occupied {:?} {}", occupied.key(), occupied.get());
        let value = occupied.into_mut();
        value.push_str(" and more");
    }
    match map.entry(Key("new")) {
        Entry::Vacant(vacant) => {
            println!("vacant {:?}", vacant.key());
            let occupied = vacant.insert_entry(String::from("made"));
            println!("inserted {:?} {}", occupied.key(), occupied.get());
        }
        Entry::Occupied(_) => println!("unexpected"),
    }
    match map.entry(Key("kept")) {
        Entry::Occupied(mut occupied) => {
            let old = occupied.insert(String::from("replaced"));
            println!("replaced {old}");
            let (key, value) = occupied.remove_entry();
            println!("removed {key:?} {value}");
        }
        Entry::Vacant(_) => println!("unexpected"),
    }
    match map.entry(Key("absent")) {
        Entry::Vacant(vacant) => {
            let key = vacant.into_key();
            println!("taken back {key:?}");
        }
        Entry::Occupied(_) => println!("unexpected"),
    }
    // A vacant entry dropped unused drops the key it holds.
    if let Entry::Vacant(vacant) = map.entry(Key("unused")) {
        println!("left {:?}", vacant.key());
    }
    let entry = map.entry(Key("new"));
    let removed = match entry {
        Entry::Occupied(occupied) => Some(occupied.remove()),
        Entry::Vacant(_) => None,
    };
    println!("{removed:?} {}", map.len());
}

fn tree_entries() {
    let mut map: BTreeMap<Key, u32> = BTreeMap::new();
    for name in ["b", "a", "b", "c", "a", "b"] {
        match map.entry(Key(name)) {
            TreeEntry::Occupied(mut occupied) => {
                *occupied.get_mut() += 1;
            }
            TreeEntry::Vacant(vacant) => {
                let value = vacant.insert(1);
                *value += 10;
            }
        }
    }
    println!("{map:?}");
    if let TreeEntry::Occupied(occupied) = map.entry(Key("c")) {
        let (key, value) = occupied.remove_entry();
        println!("removed {key:?} {value}");
    }
    if let TreeEntry::Vacant(vacant) = map.entry(Key("z")) {
        println!("vacant {:?}", vacant.key());
        println!("taken back {}", vacant.into_key().0);
    }
    println!("{map:?}");
}

fn bump_rest(held: &mut [i32; 4]) -> usize {
    let [first, rest @ ..] = held;
    *first += 1;
    rest[0] += 10;
    rest.len()
}

fn doubled_middle(held: &mut [i32; 5]) {
    let [_, middle @ .., last] = held;
    for value in middle.iter_mut() {
        *value *= 2;
    }
    middle.swap(0, 2);
    *last = 0;
}

fn sorted_tail(held: &mut [i32; 5]) -> i32 {
    match held {
        [head, tail @ ..] if tail.len() == 4 => {
            tail.sort();
            tail.reverse();
            *head + tail[0]
        }
        [..] => 0,
    }
}

fn summed(values: &mut [i32]) -> i32 {
    values.iter_mut().for_each(|value| *value += 1);
    values.iter().sum()
}

fn rest_arrays() {
    let mut held = [1, 2, 3, 4];
    println!("{} {held:?}", bump_rest(&mut held));
    let mut five = [1, 2, 3, 4, 5];
    doubled_middle(&mut five);
    println!("{five:?}");
    let mut unsorted = [5, 3, 9, 1, 7];
    println!("{} {unsorted:?}", sorted_tail(&mut unsorted));
    let mut owned = [10, 20, 30];
    let [ref mut head, ref mut tail @ ..] = owned;
    *head += 1;
    tail[1] = 99;
    let total = summed(tail);
    println!("{total} {owned:?}");
    // A `let` that only borrows binds the place itself, not a copy of it.
    let mut pair = (1, 2);
    let (ref mut first, second) = pair;
    *first += second;
    println!("{pair:?}");
    let keyed = (Key("held"), 5);
    let (ref key, count) = keyed;
    println!("{key:?} {count} {:?}", keyed.0);
    let mut grid = [[1, 2, 3], [4, 5, 6]];
    let [[corner, row @ ..], ..] = &mut grid;
    *corner = 0;
    row[1] = 7;
    println!("{grid:?}");
}

struct Stack(Vec<i32>);

impl Deref for Stack {
    type Target = Vec<i32>;

    fn deref(&self) -> &Vec<i32> {
        &self.0
    }
}

impl DerefMut for Stack {
    fn deref_mut(&mut self) -> &mut Vec<i32> {
        &mut self.0
    }
}

// SAFETY: `deref` and `deref_mut` give the field they hold, and do nothing else.
unsafe impl DerefPure for Stack {}

fn greeting(text: String) -> &'static str {
    match text {
        deref!("hello") => "greeted",
        deref!("") => "empty",
        _ => "other",
    }
}

fn first_byte(values: Vec<u8>) -> u8 {
    match values {
        deref!([first, ..]) => first,
        deref!([]) => 0,
    }
}

fn deref_alternative(value: String) -> bool {
    matches!(value, deref!("alpha") | deref!("beta"))
}

fn deref_alternative_bindings(value: Vec<u8>) -> u16 {
    match value {
        deref!([0, first, second, ..]) | deref!([.., first, second, 0]) => {
            u16::from(first) * 10 + u16::from(second)
        }
        _ => 0,
    }
}

fn assertion_kind(kind: AssertKind) -> &'static str {
    match kind {
        AssertKind::Eq => "equal",
        AssertKind::Ne => "not equal",
        AssertKind::Match => "matches",
    }
}

fn range_full(value: RangeFull) -> &'static str {
    match value {
        RangeFull => "full",
    }
}

/// A parcel whose contents a deref pattern moves out of its box.
struct Parcel {
    contents: Box<Option<String>>,
}

fn unboxed(parcel: Parcel) -> String {
    match parcel.contents {
        deref!(Some(text)) => text,
        deref!(None) => String::from("none"),
    }
}

fn shared(value: Rc<(u8, String)>) -> usize {
    match value {
        deref!((0, _)) => 0,
        deref!((count, ref text)) => usize::from(count) + text.len(),
    }
}

fn stacked(stack: &mut Stack) -> i32 {
    match stack {
        deref!(deref!([])) => -1,
        deref!(values) => {
            values.push(4);
            values.len() as i32
        }
    }
}

fn top(stack: &Stack) -> Option<i32> {
    match stack {
        deref!(deref!([.., last])) => Some(*last),
        _ => None,
    }
}

fn derefs() {
    println!(
        "{} {} {}",
        greeting(String::from("hello")),
        greeting(String::new()),
        greeting(String::from("hi"))
    );
    println!("{} {}", first_byte(vec![7, 8]), first_byte(Vec::new()));
    println!(
        "{} {} {}",
        deref_alternative(String::from("alpha")),
        deref_alternative(String::from("beta")),
        deref_alternative(String::from("gamma"))
    );
    println!(
        "{} {} {}",
        deref_alternative_bindings(vec![0, 1, 2]),
        deref_alternative_bindings(vec![9, 7, 8, 0]),
        deref_alternative_bindings(vec![1, 2, 3])
    );
    println!(
        "{} {}",
        unboxed(Parcel {
            contents: Box::new(Some(String::from("boxed")))
        }),
        unboxed(Parcel {
            contents: Box::new(None)
        })
    );
    println!(
        "{} {}",
        shared(Rc::new((0, String::from("zero")))),
        shared(Rc::new((3, String::from("four"))))
    );
    let mut stack = Stack(vec![1, 2, 3]);
    println!("{} {:?}", stacked(&mut stack), top(&stack));
    let mut empty = Stack(Vec::new());
    println!("{} {:?} {:?}", stacked(&mut empty), top(&empty), empty.0);
    println!(
        "{} {} {}",
        assertion_kind(AssertKind::Eq),
        assertion_kind(AssertKind::Ne),
        assertion_kind(AssertKind::Match)
    );
    println!("{}", range_full(..));
}

pub fn main() {
    println!("{:?}", tally(&["a", "b", "a", "c", "a", "b"]));
    hash_entries();
    tree_entries();
    rest_arrays();
    derefs();
}
