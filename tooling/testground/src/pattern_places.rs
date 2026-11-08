//! Covers: fixtures::mutable_option_patterns, fixtures::option_reference_patterns,
//! fixtures::rest_patterns, fixtures::standard_patterns.
//! Patterns that bind places: through `&mut Option` of tuples, structs, arrays, nested options,
//! enums and the whole value; through an option that holds a reference, in a `while let` too;
//! rest bindings of slices and arrays, shared and mutable, behind an option and nested; `ref` and
//! `ref mut` in a `let`; a map's entries matched by their variants; deref patterns through
//! `String`, `Vec`, `Box`, `Rc` and a crate's `DerefPure`; the standard library's own enums.

use crate::kit::Loud;
use core::panicking::AssertKind;
use std::collections::btree_map::Entry as TreeEntry;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};
use std::ops::{Deref, DerefMut, DerefPure, RangeFull};
use std::rc::Rc;

#[derive(Debug)]
struct Point {
    across: i32,
    down: i32,
}

#[derive(Debug)]
enum Shape {
    Dot(Point),
    Line(Point, Point),
}

fn bump_mixed(held: &mut Option<(i32, Option<i32>)>) -> &'static str {
    match held {
        Some((count, Some(inner))) => {
            *count += 1;
            *inner += *count;
            "inner"
        }
        Some((count, None)) => {
            *count -= 1;
            "empty"
        }
        None => "none",
    }
}

fn bump_shape(held: &mut Option<Shape>) {
    match held {
        Some(Shape::Dot(Point { across, down })) => {
            *across += 10;
            *down -= 1;
        }
        Some(Shape::Line(start, Point { down, .. })) => {
            start.down += 1;
            *down += 5;
        }
        None => {}
    }
}

fn bump_ends(held: &mut Option<[i32; 3]>) {
    if let Some([first, .., last]) = held {
        *first += 100;
        *last += 200;
    }
}

fn bump_whole(held: &mut Option<(i32, i32)>) {
    if let Some(pair) = held {
        pair.0 += 1;
        *pair = (pair.1, pair.0);
    }
}

fn first_sum(pairs: &[(i32, i32)]) -> i32 {
    match pairs.first() {
        Some((left, right)) => left + right,
        None => 0,
    }
}

fn drain(stack: &mut Vec<(i32, i32)>) -> i32 {
    if let Some((left, right)) = stack.first_mut() {
        *left += 7;
        *right += 8;
    }
    let mut total = 0;
    while let Some((remaining, weight)) = stack.last_mut() {
        if *remaining == 0 {
            stack.pop();
            continue;
        }
        *remaining -= 1;
        total += *weight;
    }
    total
}

fn shared_rest(held: &Option<[i32; 4]>) -> i32 {
    if let Some([first, rest @ .., last]) = held {
        first + rest[0] * 10 + rest[1] * 100 + last * 1000
    } else {
        -1
    }
}

fn vec_rest(held: &mut Option<Vec<i32>>) -> i32 {
    match held.as_deref_mut() {
        Some([first, rest @ .., last]) => {
            *first += 1;
            for value in rest.iter_mut() {
                *value *= 2;
            }
            *last += 1;
            i32::try_from(rest.len()).unwrap_or(-1)
        }
        Some([only]) => {
            *only = -*only;
            -1
        }
        Some([]) => -2,
        None => -3,
    }
}

fn shared_rest_of_mutable(values: &mut [i32]) -> usize {
    if let [first, ref rest @ ..] = *values {
        usize::try_from(first).unwrap_or(0) + rest.len()
    } else {
        0
    }
}

fn tail_of_tail(values: &mut [i32]) -> i32 {
    match values {
        [first, middle @ .., _] => {
            *first += 1;
            match middle {
                [_, inner @ ..] => {
                    for value in inner.iter_mut() {
                        *value += 1000;
                    }
                    i32::try_from(inner.len()).unwrap_or(-1)
                }
                [] => -1,
            }
        }
        _ => -2,
    }
}

fn arrays(held: &mut [i32; 5]) -> i32 {
    let [first, middle @ .., last] = held;
    *first += 1;
    for value in middle.iter_mut() {
        *value *= 2;
    }
    middle.swap(0, 2);
    *last = 0;
    match held {
        [head, tail @ ..] if tail.len() == 4 => {
            tail.sort();
            tail.reverse();
            *head + tail[0]
        }
        [..] => 0,
    }
}

fn places() {
    let mut mixed = [Some((1, Some(10))), Some((1, None)), None];
    let outcomes: Vec<&str> = mixed.iter_mut().map(bump_mixed).collect();
    println!("{mixed:?} {outcomes:?}");
    let mut shapes = [
        Some(Shape::Dot(Point { across: 0, down: 0 })),
        Some(Shape::Line(
            Point { across: 1, down: 1 },
            Point { across: 2, down: 2 },
        )),
        None,
    ];
    shapes.iter_mut().for_each(bump_shape);
    let mut row = Some([1, 2, 3]);
    bump_ends(&mut row);
    let mut whole = Some((1, 5));
    bump_whole(&mut whole);
    println!("{shapes:?} {row:?} {whole:?}");
    let mut stack = vec![(2, 10), (1, 100)];
    println!(
        "{} {} {} {stack:?}",
        first_sum(&[(1, 2)]),
        first_sum(&[]),
        drain(&mut stack)
    );
    let mut whole = vec![1, 2, 3, 4];
    println!(
        "{} {} {}",
        shared_rest_of_mutable(&mut whole[1..]),
        tail_of_tail(&mut whole[1..]),
        tail_of_tail(&mut whole[4..])
    );
    let mut wide = [1, 2, 3, 4, 5, 6];
    println!(
        "{whole:?} {} {} {} {wide:?}",
        tail_of_tail(&mut wide),
        tail_of_tail(&mut wide[..2]),
        shared_rest(&None)
    );
    let mut held = [
        Some(vec![1, 2, 3, 4, 5]),
        Some(vec![7]),
        Some(Vec::new()),
        None,
    ];
    let lengths: Vec<i32> = held.iter_mut().map(vec_rest).collect();
    println!("{lengths:?} {held:?} {}", shared_rest(&Some([1, 2, 3, 4])));
    let mut five = [5, 3, 9, 1, 7];
    println!("{} {five:?}", arrays(&mut five));
    let mut owned = [10, 20, 30];
    let [ref mut head, ref mut tail @ ..] = owned;
    *head += 1;
    tail[1] = 99;
    let mut pair = (1, 2);
    let (ref mut first, second) = pair;
    *first += second;
    let keyed = (Loud("held"), 5);
    let (ref key, count) = keyed;
    println!("{owned:?} {pair:?} {key:?} {count} {:?}", keyed.0);
    let mut grid = [[1, 2, 3], [4, 5, 6]];
    let [[corner, row @ ..], ..] = &mut grid;
    *corner = 0;
    row[1] = 7;
    println!("{grid:?}");
}

fn hash_entries() {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in ["a", "b", "a"] {
        match counts.entry(word) {
            Entry::Occupied(mut occupied) => *occupied.get_mut() += 1,
            Entry::Vacant(vacant) => {
                vacant.insert(1);
            }
        }
    }
    println!("{:?} {:?}", counts.get("a"), counts.get("b"));
    let mut map: HashMap<Loud, String> = HashMap::new();
    map.insert(Loud("kept"), String::from("first"));
    if let Entry::Occupied(occupied) = map.entry(Loud("kept")) {
        println!("occupied {:?} {}", occupied.key(), occupied.get());
        occupied.into_mut().push_str(" and more");
    }
    if let Entry::Vacant(vacant) = map.entry(Loud("new")) {
        println!("vacant {:?}", vacant.key());
        let occupied = vacant.insert_entry(String::from("made"));
        println!("inserted {:?} {}", occupied.key(), occupied.get());
    }
    if let Entry::Occupied(mut occupied) = map.entry(Loud("kept")) {
        println!("replaced {}", occupied.insert(String::from("replaced")));
        let (key, value) = occupied.remove_entry();
        println!("removed {key:?} {value}");
    }
    if let Entry::Vacant(vacant) = map.entry(Loud("absent")) {
        println!("taken back {:?}", vacant.into_key());
    }
    if let Entry::Vacant(vacant) = map.entry(Loud("unused")) {
        println!("left {:?}", vacant.key());
    }
    let removed = match map.entry(Loud("new")) {
        Entry::Occupied(occupied) => Some(occupied.remove()),
        Entry::Vacant(_) => None,
    };
    println!("{removed:?} {}", map.len());
}

fn tree_entries() {
    let mut map: BTreeMap<Loud, u32> = BTreeMap::new();
    for name in ["b", "a", "b", "c"] {
        match map.entry(Loud(name)) {
            TreeEntry::Occupied(mut occupied) => *occupied.get_mut() += 1,
            TreeEntry::Vacant(vacant) => *vacant.insert(1) += 10,
        }
    }
    println!("{map:?}");
    if let TreeEntry::Occupied(occupied) = map.entry(Loud("c")) {
        let (key, value) = occupied.remove_entry();
        println!("removed {key:?} {value}");
    }
    if let TreeEntry::Vacant(vacant) = map.entry(Loud("z")) {
        println!("vacant {:?}", vacant.key());
        println!("taken back {}", vacant.into_key().name());
    }
    println!("{map:?}");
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
        deref!("alpha") | deref!("beta") => "letter",
        deref!("") => "empty",
        _ => "other",
    }
}

fn bytes(value: Vec<u8>) -> u16 {
    match value {
        deref!([0, first, second, ..]) | deref!([.., first, second, 0]) => {
            u16::from(first) * 10 + u16::from(second)
        }
        deref!([first, ..]) => u16::from(first),
        deref!([]) => 0,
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

fn stacked(stack: &mut Stack) -> usize {
    match stack {
        deref!(deref!([])) => 0,
        deref!(values) => {
            values.push(4);
            values.len()
        }
    }
}

fn top(stack: &Stack) -> Option<i32> {
    match stack {
        deref!(deref!([.., last])) => Some(*last),
        _ => None,
    }
}

fn assertion(kind: AssertKind) -> &'static str {
    match kind {
        AssertKind::Eq => "equal",
        AssertKind::Ne => "not equal",
        AssertKind::Match => "matches",
    }
}

fn full(value: RangeFull) -> &'static str {
    match value {
        RangeFull => "full",
    }
}

fn derefs() {
    println!(
        "{:?}",
        ["hello", "beta", "", "hi"].map(|text| greeting(text.to_owned()))
    );
    println!(
        "{:?}",
        [vec![0, 1, 2], vec![9, 7, 8, 0], vec![5, 2], Vec::new()].map(bytes)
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
    let mut empty = Stack(Vec::new());
    println!(
        "{} {:?} {} {:?} {:?}",
        stacked(&mut stack),
        top(&stack),
        stacked(&mut empty),
        top(&empty),
        empty.0
    );
    println!(
        "{} {} {} {}",
        assertion(AssertKind::Eq),
        assertion(AssertKind::Ne),
        assertion(AssertKind::Match),
        full(..)
    );
}

pub fn main() {
    places();
    hash_entries();
    tree_entries();
    derefs();
}
