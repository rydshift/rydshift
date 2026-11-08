//! Covers: fixtures::mem_places, fixtures::value_semantics.
//! Places written through: a mutable reference to a local, a field and an element; `std::mem`'s
//! `replace`, `take` and `swap` of numbers, structs, vectors, strings and boxes; an assignment
//! through a reference to a cell, a shared pointer, a lock, an atomic, a heap's top and a
//! future, which replaces what the caller holds; `forget` and `drop`.

use std::cell::{Cell, RefCell};
use std::collections::BinaryHeap;
use std::hint::black_box;
use std::mem;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, RwLock};

use crate::kit::Loud;

#[derive(Clone, Debug, Default, PartialEq)]
struct Record {
    name: String,
    score: i32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Point {
    horizontal: i32,
    vertical: i32,
}

fn bump(value: &mut i32) {
    *value += 1;
}

/// Fresh locals each call: nothing a call writes is seen by the next.
fn bumped() -> (i32, Point, Vec<i32>) {
    let mut local = 1;
    let mut point = Point {
        horizontal: 2,
        vertical: 3,
    };
    let mut values = vec![4, 5, 6];
    bump(&mut local);
    bump(&mut point.horizontal);
    bump(&mut values[1]);
    (local, point, values)
}

fn consume(mut record: Record) -> Record {
    record.score += 1;
    record
}

fn assign(
    target: &mut Record,
    text: &mut String,
    values: &mut Vec<i32>,
    boxed: &mut Box<i32>,
    replacement: Box<i32>,
) {
    *target = Record {
        name: "new".to_owned(),
        score: 9,
    };
    *text = String::from("set");
    *values = vec![4, 5];
    *boxed = replacement;
}

fn append(text: &mut String, suffix: &str) {
    text.push_str(suffix);
    text.push('!');
    text.insert(0, '[');
    *text += "]";
}

fn swaps() {
    let mut count = 7;
    println!("replace {} {count}", mem::replace(&mut count, 0));
    let mut point = Point {
        horizontal: 1,
        vertical: 2,
    };
    mem::swap(&mut point.horizontal, &mut point.vertical);
    let old = mem::replace(&mut point.horizontal, 8);
    let mut first = Record {
        name: "first".to_owned(),
        score: 3,
    };
    let mut second = Record::default();
    mem::swap(&mut first, &mut second);
    let taken = mem::take(&mut second);
    println!("structs {point:?} {old} {first:?} {second:?} {taken:?}");
    let mut values = vec![1, 2, 3];
    let previous = mem::replace(&mut values, vec![9]);
    values.push(10);
    let mut more = vec![6, 7];
    mem::swap(&mut values, &mut more);
    let emptied = mem::take(&mut values);
    let old_element = mem::replace(&mut more[1], 11);
    println!("vectors {previous:?} {emptied:?} {values:?} {more:?} {old_element}");
    let mut texts = vec!["left".to_owned(), "right".to_owned()];
    let (left, right) = texts.split_at_mut(1);
    mem::swap(&mut left[0], &mut right[0]);
    let element = mem::take(&mut texts[1]);
    texts.push(element);
    let mut text = String::from("before");
    let was = mem::replace(&mut text, String::from("after"));
    let suffix = String::from("…");
    text += &suffix;
    let mut locals = (String::from("l"), String::from("r"));
    mem::swap(&mut locals.0, &mut locals.1);
    let taken_text = mem::take(&mut locals.0);
    println!("strings {texts:?} {was} {text} {locals:?} {taken_text:?}");
    let mut boxed = Box::new(1);
    let unboxed = mem::replace(&mut boxed, Box::new(2));
    println!("boxes {unboxed} {boxed}");
}

fn through_references() {
    let mut record = Record {
        name: "old".to_owned(),
        score: 1,
    };
    let mut text = String::from("unset");
    let mut values = vec![1];
    let mut boxed = Box::new(0);
    assign(&mut record, &mut text, &mut values, &mut boxed, Box::new(6));
    println!("assigned {record:?} {text} {values:?} {boxed}");
    for seed in ["", "é"] {
        let mut built = seed.to_owned();
        append(&mut built, " plus");
        println!("built {built:?}");
    }
    let mut cell = Cell::new(String::from("old cell"));
    let cell_ref = &mut cell;
    *cell_ref = Cell::new(String::from("new cell"));
    let mut ref_cell = RefCell::new(String::from("old ref cell"));
    let ref_cell_ref = &mut ref_cell;
    *ref_cell_ref = RefCell::new(String::from("new ref cell"));
    println!("{} {}", cell.into_inner(), ref_cell.into_inner());
    let old_rc = Rc::new(String::from("old rc"));
    let retained = Rc::clone(&old_rc);
    let mut rc = old_rc;
    let rc_ref = &mut rc;
    *rc_ref = Rc::new(String::from("new rc"));
    println!("{retained} {rc}");
    let mut mutex = Mutex::new(String::from("old mutex"));
    let mutex_ref = &mut mutex;
    *mutex_ref = Mutex::new(String::from("new mutex"));
    match mutex.into_inner() {
        Ok(value) => println!("{value}"),
        Err(poisoned) => println!("{}", poisoned.into_inner()),
    }
    let mut lock = RwLock::new(String::from("old lock"));
    let lock_ref = &mut lock;
    *lock_ref = RwLock::new(String::from("new lock"));
    match lock.read() {
        Ok(value) => println!("{}", *value),
        Err(poisoned) => println!("{}", *poisoned.into_inner()),
    }
    let mut atomic = AtomicU32::new(1);
    let atomic_ref = &mut atomic;
    *atomic_ref = AtomicU32::new(2);
    println!("{}", atomic.load(Ordering::Relaxed));
    let mut first_heap = BinaryHeap::from([1, 3]);
    let mut second_heap = BinaryHeap::from([2, 4]);
    if let (Some(mut first), Some(second)) = (first_heap.peek_mut(), second_heap.peek_mut()) {
        let first_ref = &mut first;
        *first_ref = second;
        *first = 9;
    }
    println!(
        "{:?} {:?}",
        first_heap.into_sorted_vec(),
        second_heap.into_sorted_vec()
    );
    let mut future = numbered(1);
    let future_ref = &mut future;
    *future_ref = numbered(2);
    let _future = future;
}

async fn numbered(value: u8) -> u8 {
    value
}

fn values() {
    for _ in 0..2 {
        println!("bumped {:?}", bumped());
    }
    let original = Point {
        horizontal: 1,
        vertical: 2,
    };
    let mut changed = original;
    changed.horizontal = 9;
    let updated = Point {
        horizontal: 5,
        ..original
    };
    println!("copied {original:?} {changed:?} {updated:?}");
    let record = Record {
        name: "item".to_owned(),
        score: 4,
    };
    println!("consume {:?}", consume(record.clone()));
    println!(
        "equal {} {}",
        record == record.clone(),
        record == Record::default()
    );
    println!("tuple equal {}", (1, "a") == black_box((1, "a")));
    let mut all = vec![0, 1];
    for value in all.iter_mut() {
        *value += 1;
    }
    let mut nested = vec![vec![1, 2], vec![3]];
    nested[0][1] = 9;
    nested[1].push(4);
    let mut points = vec![
        Point::default(),
        Point {
            horizontal: 2,
            vertical: 2,
        },
    ];
    for point in &mut points {
        point.horizontal += 10;
    }
    let mut scalar = 5;
    let taken = mem::take(&mut scalar);
    println!("mutated {all:?} {nested:?} {points:?} {taken} {scalar}");
    let mut text = String::new();
    text.push('a');
    text.push_str("bc");
    text.insert(1, '-');
    text.truncate(3);
    text += "!";
    println!("text {text:?}");
    text.clear();
    println!("cleared {text:?}");
    let mut referenced = 2;
    let read = || referenced * 2;
    let first = read();
    referenced = 4;
    let copied = referenced;
    let moved = move || copied + 1;
    referenced = 8;
    println!("captures {first} {} {referenced}", moved());
}

pub fn main() {
    values();
    swaps();
    through_references();
    mem::forget(Loud("forgotten"));
    let dropped = Loud("dropped");
    println!("before drop");
    drop(dropped);
    println!("after drop");
}
