//! Covers: fixtures::destructor_panics, fixtures::drop_forgotten, fixtures::drop_labelled_blocks,
//! fixtures::drop_order_aggregates, fixtures::drop_temporary_parts.
//! Rust's order of drops: a struct's, a tuple's and a variant's fields first to last, elements
//! first to last, locals last to first, a labelled block or loop left early, the rest of a
//! temporary a part moved out of; what is forgotten or held by `ManuallyDrop` never; and what a
//! destructor that panics still drops, or the abort of a second panic while one unwinds.

use std::collections::{BTreeMap, VecDeque};
use std::mem::{self, ManuallyDrop};
use std::task::Poll;

use crate::kit::{Brittle, Loud, Tick};

struct Pair {
    left: Loud,
    right: Loud,
}

enum Holder {
    Two(Loud, Loud),
    Named { only: Loud },
}

impl Holder {
    fn names(&self) -> String {
        match self {
            Holder::Two(first, second) => format!("{} and {}", first.0, second.0),
            Holder::Named { only } => only.0.to_owned(),
        }
    }
}

struct Guarded {
    _inner: Brittle,
}

impl Drop for Guarded {
    fn drop(&mut self) {
        println!("drop guarded");
        panic!("guarded");
    }
}

struct Boxed {
    inner: Box<Tick>,
    other: Tick,
}

fn ticked(left: u8, right: u8) -> (Tick, Tick) {
    (Tick(left), Tick(right))
}

fn maybe(value: u8) -> (Option<Tick>, Tick) {
    (Some(Tick(value)), Tick(value + 1))
}

fn aggregates() {
    {
        let _first = Loud("local first");
        let _second = Loud("local second");
        let pair = Pair {
            left: Loud("pair left"),
            right: Loud("pair right"),
        };
        let _tuple = (Loud("tuple 0"), Loud("tuple 1"));
        let _array = [Loud("array 0"), Loud("array 1")];
        let mut vector = vec![Loud("vec 0")];
        vector.push(Loud("vec 1"));
        let two = Holder::Two(Loud("variant 0"), Loud("variant 1"));
        let named = Holder::Named {
            only: Loud("variant named"),
        };
        println!(
            "holding {} {} {} {}",
            pair.left.0,
            pair.right.0,
            two.names(),
            named.names()
        );
    }
    let mut pair = Pair {
        left: Loud("old left"),
        right: Loud("kept right"),
    };
    pair.left = Loud("new left");
    println!("now {} and {}", pair.left.0, pair.right.0);
}

fn labelled() {
    let result = 'outer: {
        let _outer = Tick(1);
        for index in 0..3 {
            let _each = Tick(10 + index);
            if index == 1 {
                break 'outer index * 100;
            }
        }
        let _never = Tick(99);
        0
    };
    println!("result {result}");
    let mut count = 0;
    'search: loop {
        let _searched = Tick(20 + count);
        count += 1;
        while count < 5 {
            let _inner = Tick(30 + count);
            count += 1;
            if count == 3 {
                continue 'search;
            }
            if count == 5 {
                break 'search;
            }
        }
    }
    println!("count {count}");
}

fn forgotten() {
    mem::forget(Loud("forgotten"));
    let manual = ManuallyDrop::new(Loud("manual"));
    let released = ManuallyDrop::into_inner(ManuallyDrop::new(Loud("released")));
    println!("manual {} released {}", manual.0, released.0);
    let mut counter = ManuallyDrop::new(5_u32);
    *counter += 1;
    let copied = counter;
    *counter += 10;
    println!("counter {} copied {} {:?}", *counter, *copied, counter);
    let mut labels = ManuallyDrop::new(vec![String::from("a")]);
    labels.push(String::from("b"));
    println!("labels {:?} {}", labels, labels.len());
    let unboxed = *Box::new(Loud("boxed"));
    let inner = **Box::new(Box::new(Loud("nested")));
    println!("unboxed {} {}", unboxed.0, inner.0);
}

fn temporary_parts() {
    let first = ticked(41, 42).0;
    println!("took {}", first.0);
    if let (Some(kept), _) = maybe(43) {
        println!("kept {}", kept.0);
    }
    match maybe(45) {
        (Some(left), _) => println!("left {}", left.0),
        (None, other) => println!("other {}", other.0),
    }
    let (boxed_left, _) = *Box::new(ticked(49, 50));
    println!("boxed left {} {}", boxed_left.0, ticked(47, 48).1.0);
    let holder = Boxed {
        inner: Box::new(Tick(51)),
        other: Tick(52),
    };
    let inner = *holder.inner;
    println!("inner {} beside {}", inner.0, holder.other.0);
    let pair = (Box::new(Tick(53)), Tick(54));
    let boxed_first = *pair.0;
    println!("first {}", boxed_first.0);
    if let Poll::Ready((ready, _)) = Poll::Ready((Tick(55), Tick(56))) {
        println!("ready {}", ready.0);
    }
}

pub fn main() {
    aggregates();
    labelled();
    forgotten();
    temporary_parts();
    println!("end of main");
}

pub fn panic_case_field() {
    let _pair = (
        Brittle::panicking("first field"),
        Brittle::quiet("second field"),
    );
}

pub fn panic_case_destructor() {
    let _guarded = Guarded {
        _inner: Brittle::quiet("guarded inner"),
    };
}

pub fn panic_case_element() {
    let _values = Vec::from([
        Brittle::quiet("before"),
        Brittle::panicking("element"),
        Brittle::quiet("after"),
    ]);
}

pub fn panic_case_entry() {
    let _map = BTreeMap::from([
        (1, Brittle::quiet("entry one")),
        (2, Brittle::panicking("entry two")),
        (3, Brittle::quiet("entry three")),
    ]);
}

pub fn panic_case_local() {
    let _earlier = Brittle::quiet("earlier");
    let _later = Brittle::panicking("later");
}

pub fn panic_case_collect() {
    let _values: Vec<Tick> = (14..18)
        .map(|name| {
            if name == 16 {
                panic!("no tick {name}");
            }
            Tick(name)
        })
        .collect();
}

pub fn panic_case_collect_deque() {
    let _values: VecDeque<Tick> = (18..21)
        .map(|name| {
            if name == 20 {
                panic!("no tick {name}");
            }
            Tick(name)
        })
        .collect();
}

pub fn panic_case_while_unwinding() {
    let _first = Brittle::quiet("first");
    let _second = Brittle::panicking("second");
    let _third = Brittle::quiet("third");
    panic!("first panic");
}

pub fn panic_case_temporary_pattern() {
    let (left, _) = ticked(17, 18);
    println!("panicking with {}", left.0);
    panic!("panic after temporary pattern");
}
