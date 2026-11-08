//! Covers: fixtures::iterator_drops, fixtures::iterator_adapter_drops.
//! A loop over an adapter of values with destructors drops each item at the end of its
//! iteration, and what the adapter still holds when the loop ends early: a peeked item, the half
//! of a pair whose other half ran out, the rest of an inner collection. An adapter drops what
//! it rejects as it rejects it, a consumer what it passes over, and a panic in a closure drops
//! what the adapter and the loop hold.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hint::black_box;
use std::rc::Rc;

use crate::kit::{Tick, ticks, walk};

fn adapters() {
    walk!("mapped", (0..3).map(Tick), 9);
    walk!("mapped until", (10..15).map(Tick), 12);
    walk!(
        "filter mapped",
        (20..26).filter_map(|value| (value % 2 == 0).then_some(Tick(value))),
        9
    );
    for (left, right) in (30..34).map(Tick).zip(ticks(40..42)) {
        println!("zipped {} {}", left.0, right.0);
    }
    let mut peeked = (70..74).map(Tick).peekable();
    if let Some(next) = peeked.peek() {
        println!("peeked {}", next.0);
    }
    walk!("peekable", peeked, 71);
    let mut peeked = (80..83).map(Tick).peekable();
    println!("peeked {:?}", peeked.peek().map(|next| next.0));
    drop(peeked);
    walk!(
        "flat mapped",
        (0..3u8).flat_map(|value| vec![Tick(90 + value), Tick(100 + value)]),
        91
    );
    walk!("chained", (110..112).map(Tick).chain(ticks(120..122)), 120);
    for (index, tick) in (130..137).map(Tick).skip(2).take(3).enumerate() {
        println!("enumerated {index} {}", tick.0);
    }
    walk!(
        "flattened",
        vec![ticks(140..142), ticks(142..144)].into_iter().flatten(),
        140
    );
    walk!("reversed", ticks(150..154).into_iter().rev(), 152);
    walk!("stepped", ticks(160..167).into_iter().step_by(2), 164);
    walk!(
        "scanned",
        (170..175).scan(0u8, |count, value| {
            *count += 1;
            (*count < 3).then(|| Tick(value))
        }),
        0
    );
    walk!(
        "inspected",
        ticks(180..183)
            .into_iter()
            .inspect(|tick| println!("inspect {}", tick.0))
            .fuse(),
        181
    );
    walk!(
        "taken while",
        ticks(190..195).into_iter().take_while(|tick| tick.0 < 192),
        0
    );
    walk!(
        "skipped while",
        ticks(200..206).into_iter().skip_while(|tick| tick.0 < 202),
        203
    );
    walk!(
        "mapped while",
        ticks(210..215)
            .into_iter()
            .map_while(|tick| (tick.0 < 212).then_some(tick)),
        0
    );
    let mut values = ticks(220..225).into_iter();
    walk!("by ref", values.by_ref(), 221);
    println!("left {}", values.len());
    walk!("rest", values, 0);
    let mut values = ticks(230..236);
    walk!("drained", values.drain(1..4), 232);
    println!("left {}", values.len());
}

fn collections() {
    walk!(
        "queue",
        ticks(240..243).into_iter().collect::<VecDeque<Tick>>(),
        241
    );
    let ordered: BTreeMap<u8, Tick> = (244..248).map(|key| (key, Tick(key))).collect();
    for (key, tick) in ordered {
        if key == 245 {
            println!("ordered break at {}", tick.0);
            break;
        }
    }
    let duplicated: BTreeMap<u8, Tick> = [(1u8, 1u8), (2, 2), (1, 3)]
        .into_iter()
        .map(|(key, value)| (key, Tick(value)))
        .collect();
    println!("duplicated {}", duplicated.len());
    drop(duplicated);
    let hashed: HashMap<u8, Tick> = [(1u8, 4u8), (1, 5)]
        .into_iter()
        .map(|(key, value)| (key, Tick(value)))
        .collect();
    println!("hashed {}", hashed.len());
    drop(hashed);
    for (key, tick) in HashMap::from([(1, Tick(250))]) {
        println!("hashed {key} {}", tick.0);
    }
    walk!("optional", Some(Tick(252)), 0);
}

fn consumers() {
    let kept: Vec<Tick> = ticks(0..5)
        .into_iter()
        .filter(|item| item.0 % 2 == 0)
        .collect();
    let middle: Vec<Tick> = ticks(10..16).into_iter().skip(2).take(2).collect();
    println!("kept {} middle {}", kept.len(), middle.len());
    drop((kept, middle));
    let counted = ticks(20..23).into_iter();
    println!("counted {}", counted.count());
    println!(
        "last {:?}",
        ticks(30..33).into_iter().last().map(|item| item.0)
    );
    println!(
        "nth {:?}",
        ticks(40..45).into_iter().nth(2).map(|item| item.0)
    );
    println!(
        "found {:?}",
        ticks(50..55)
            .into_iter()
            .find(|item| item.0 == 52)
            .map(|item| item.0)
    );
    println!(
        "largest {:?}",
        ticks(60..64)
            .into_iter()
            .max_by_key(|item| item.0 % 3)
            .map(|item| item.0)
    );
    let mapped: Vec<Tick> = (0..4).map(Tick).filter(|item| item.0 != 1).collect();
    println!("mapped {}", mapped.len());
    drop(mapped);
    let mut iterator = ticks(70..74).into_iter().map(|item| Tick(item.0 + 100));
    let first = iterator.next();
    drop(iterator);
    println!("first {:?}", first.as_ref().map(|item| item.0));
    drop(first);
    let stepped: Vec<Tick> = ticks(80..86).into_iter().step_by(2).collect();
    let prefix: Vec<Tick> = ticks(90..95)
        .into_iter()
        .take_while(|item| item.0 < 92)
        .collect();
    println!("stepped {} prefix {}", stepped.len(), prefix.len());
    drop((stepped, prefix));
    let shared = Rc::new(5);
    let clones: Vec<Rc<i32>> = (0..3).map(|_| Rc::clone(&shared)).collect();
    println!("count {}", Rc::strong_count(&shared));
    let skipped = clones.into_iter().skip(1).count();
    println!("skipped {skipped} count {}", Rc::strong_count(&shared));
    println!("upgrade {}", Rc::downgrade(&shared).upgrade().is_some());
}

pub fn main() {
    adapters();
    collections();
    consumers();
    println!("end");
}

pub fn panic_case_loop_body() {
    let values = [1u8, 2];
    for tick in (0..3).map(Tick) {
        println!("{}", values[usize::from(black_box(tick.0))]);
    }
}

pub fn panic_case_map_closure() {
    let mapped = ticks(0..4).into_iter().map(|tick| {
        if black_box(tick.0) == 2 {
            panic!("mapped {}", tick.0);
        }
        (tick.0, tick)
    });
    for (value, tick) in mapped {
        println!("mapped {value} {}", tick.0);
    }
}

pub fn panic_case_filter_closure() {
    walk!(
        "filtered",
        ticks(10..14)
            .into_iter()
            .filter(|tick| black_box(tick.0) != 12 || panic!("filtered {}", tick.0)),
        0
    );
}

pub fn panic_case_take_while_closure() {
    walk!(
        "taken",
        ticks(20..24)
            .into_iter()
            .take_while(|tick| black_box(tick.0) != 21 || panic!("take_while {}", tick.0)),
        0
    );
}

pub fn panic_case_skip_while_closure() {
    walk!(
        "skipped",
        ticks(30..34)
            .into_iter()
            .skip_while(|tick| black_box(tick.0) != 31 || panic!("skip_while {}", tick.0)),
        0
    );
}

pub fn panic_case_inspect_closure() {
    walk!(
        "inspected",
        ticks(40..44).into_iter().inspect(|tick| {
            if black_box(tick.0) == 41 {
                panic!("inspected {}", tick.0);
            }
        }),
        0
    );
}

pub fn panic_case_find_closure() {
    let found = ticks(50..54)
        .into_iter()
        .find(|tick| black_box(tick.0) == 51 && panic!("found {}", tick.0));
    println!("unreachable {}", found.is_some());
}

pub fn panic_case_for_each_closure() {
    ticks(60..64).into_iter().for_each(|tick| {
        if black_box(tick.0) == 61 {
            panic!("visited {}", tick.0);
        }
    });
}

pub fn panic_case_fold_closure() {
    let total = ticks(70..74).into_iter().fold(0u8, |total, tick| {
        if black_box(tick.0) == 71 {
            panic!("folded {}", tick.0);
        }
        total + tick.0
    });
    println!("unreachable {total}");
}

pub fn panic_case_max_by_closure() {
    let largest = ticks(80..84).into_iter().max_by(|left, right| {
        if black_box(right.0) == 82 {
            panic!("compared {} {}", left.0, right.0);
        }
        left.0.cmp(&right.0)
    });
    println!("unreachable {}", largest.is_some());
}

pub fn panic_case_max_by_key_closure() {
    let largest = ticks(90..94).into_iter().max_by_key(|tick| {
        if black_box(tick.0) == 92 {
            panic!("keyed {}", tick.0);
        }
        tick.0
    });
    println!("unreachable {}", largest.is_some());
}

pub fn panic_case_partition_closure() {
    let (low, high): (Vec<Tick>, Vec<Tick>) = ticks(100..105).into_iter().partition(|tick| {
        if black_box(tick.0) == 103 {
            panic!("partitioned {}", tick.0);
        }
        tick.0 % 2 == 0
    });
    println!("unreachable {} {}", low.len(), high.len());
}

pub fn panic_case_next_if_closure() {
    let mut values = ticks(110..113).into_iter().peekable();
    let first = values.next_if(|tick| black_box(tick.0) == 110);
    println!("first {}", first.is_some());
    drop(first);
    let second = values.next_if(|tick| black_box(tick.0) == 111 && panic!("next_if {}", tick.0));
    println!("unreachable {}", second.is_some());
}
