//! A `for` loop over an adapter that yields values with destructors drops each item at the end
//! of its iteration, and what the adapter still holds when the loop ends early drops with it:
//! a peeked item, the half of a pair whose other half ran out, the rest of an inner collection.
//! An adapter that rejects an item drops it as it rejects it, and a collection taken by value
//! drops what the loop did not reach.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hint::black_box;

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn noisy(range: std::ops::Range<u8>) -> Vec<Noisy> {
    range.map(Noisy).collect()
}

fn mapped() {
    for noisy in (0..3).map(Noisy) {
        println!("mapped {}", noisy.0);
    }
}

fn mapped_until(stop: u8) {
    for noisy in (10..15).map(Noisy) {
        if noisy.0 == stop {
            println!("break at {}", noisy.0);
            break;
        }
        println!("mapped {}", noisy.0);
    }
}

fn filter_mapped() {
    for noisy in (20..26).filter_map(|value| {
        if value % 2 == 0 {
            Some(Noisy(value))
        } else {
            None
        }
    }) {
        println!("filter_mapped {}", noisy.0);
    }
}

fn zipped() {
    for (left, right) in (30..34).map(Noisy).zip((40..42).map(Noisy)) {
        println!("zipped {} {}", left.0, right.0);
    }
}

fn zipped_owned() {
    for (left, right) in noisy(50..53).into_iter().zip(noisy(60..62)) {
        println!("zipped owned {} {}", left.0, right.0);
    }
}

fn peeked() {
    let mut values = (70..74).map(Noisy).peekable();
    if let Some(next) = values.peek() {
        println!("peeked {}", next.0);
    }
    for noisy in values {
        if noisy.0 == 71 {
            break;
        }
        println!("peekable {}", noisy.0);
    }
}

fn peeked_and_dropped() {
    let mut values = (80..83).map(Noisy).peekable();
    if let Some(next) = values.peek() {
        println!("peeked {}", next.0);
    }
    drop(values);
    println!("after peekable");
}

fn flat_mapped() {
    for noisy in (0..3u8).flat_map(|value| vec![Noisy(90 + value), Noisy(100 + value)]) {
        if noisy.0 == 91 {
            println!("break at {}", noisy.0);
            break;
        }
        println!("flat_mapped {}", noisy.0);
    }
}

fn chained() {
    for noisy in (110..112).map(Noisy).chain(noisy(120..122)) {
        if noisy.0 == 120 {
            break;
        }
        println!("chained {}", noisy.0);
    }
}

fn taken_and_skipped() {
    for (index, noisy) in (130..137).map(Noisy).skip(2).take(3).enumerate() {
        println!("enumerated {index} {}", noisy.0);
    }
}

fn flattened() {
    for noisy in vec![noisy(140..142), noisy(142..144)].into_iter().flatten() {
        if noisy.0 == 140 {
            println!("break at {}", noisy.0);
            break;
        }
    }
}

fn reversed() {
    for noisy in noisy(150..154).into_iter().rev() {
        if noisy.0 == 152 {
            println!("break at {}", noisy.0);
            break;
        }
        println!("reversed {}", noisy.0);
    }
}

fn stepped() {
    for noisy in noisy(160..167).into_iter().step_by(2) {
        if noisy.0 == 164 {
            println!("break at {}", noisy.0);
            break;
        }
        println!("stepped {}", noisy.0);
    }
}

fn scanned() {
    let scanned = (170..175).scan(0u8, |count, value| {
        *count += 1;
        (*count < 3).then(|| Noisy(value))
    });
    for noisy in scanned {
        println!("scanned {}", noisy.0);
    }
}

fn inspected() {
    for noisy in noisy(180..183)
        .into_iter()
        .inspect(|noisy| println!("inspect {}", noisy.0))
        .fuse()
    {
        if noisy.0 == 181 {
            println!("break at {}", noisy.0);
            break;
        }
    }
}

fn taken_while() {
    for noisy in noisy(190..195)
        .into_iter()
        .take_while(|noisy| noisy.0 < 192)
    {
        println!("taken while {}", noisy.0);
    }
    println!("after take_while");
}

fn skipped_while() {
    for noisy in noisy(200..206)
        .into_iter()
        .skip_while(|noisy| noisy.0 < 202)
    {
        if noisy.0 == 203 {
            println!("break at {}", noisy.0);
            break;
        }
        println!("skipped while {}", noisy.0);
    }
}

fn mapped_while() {
    for noisy in noisy(210..215)
        .into_iter()
        .map_while(|noisy| (noisy.0 < 212).then_some(noisy))
    {
        println!("mapped while {}", noisy.0);
    }
    println!("after map_while");
}

fn by_reference() {
    let mut values = noisy(220..225).into_iter();
    for noisy in values.by_ref() {
        if noisy.0 == 221 {
            println!("break at {}", noisy.0);
            break;
        }
    }
    println!("left {}", values.len());
    for noisy in values {
        println!("rest {}", noisy.0);
    }
}

fn drained() {
    let mut values = noisy(230..236);
    for noisy in values.drain(1..4) {
        if noisy.0 == 232 {
            println!("break at {}", noisy.0);
            break;
        }
    }
    println!("left {}", values.len());
}

fn collections() {
    let queue: VecDeque<Noisy> = noisy(240..243).into_iter().collect();
    for noisy in queue {
        if noisy.0 == 241 {
            println!("break at {}", noisy.0);
            break;
        }
    }
    let ordered: BTreeMap<u8, Noisy> = (244..248).map(|key| (key, Noisy(key))).collect();
    for (key, noisy) in ordered {
        if key == 245 {
            println!("break at {}", noisy.0);
            break;
        }
    }
    // Collected with a key twice: the entry of the first is dropped as the collection is built.
    let duplicated: BTreeMap<u8, Noisy> = [(1u8, 1u8), (2, 2), (1, 3)]
        .into_iter()
        .map(|(key, value)| (key, Noisy(value)))
        .collect();
    println!("duplicated {}", duplicated.len());
    drop(duplicated);
    let hashed: HashMap<u8, Noisy> = [(1u8, 4u8), (1, 5)]
        .into_iter()
        .map(|(key, value)| (key, Noisy(value)))
        .collect();
    println!("hashed {}", hashed.len());
    drop(hashed);
    for (key, noisy) in HashMap::from([(1, Noisy(250))]) {
        println!("hashed {key} {}", noisy.0);
    }
    for noisy in Some(Noisy(252)).into_iter() {
        println!("optional {}", noisy.0);
    }
}

pub fn main() {
    println!("map");
    mapped();
    println!("map until");
    mapped_until(12);
    println!("filter_map");
    filter_mapped();
    println!("zip");
    zipped();
    println!("zip owned");
    zipped_owned();
    println!("peekable");
    peeked();
    println!("peekable dropped");
    peeked_and_dropped();
    println!("flat_map");
    flat_mapped();
    println!("chain");
    chained();
    println!("skip take enumerate");
    taken_and_skipped();
    println!("flatten");
    flattened();
    println!("rev");
    reversed();
    println!("step_by");
    stepped();
    println!("scan");
    scanned();
    println!("inspect fuse");
    inspected();
    println!("take_while");
    taken_while();
    println!("skip_while");
    skipped_while();
    println!("map_while");
    mapped_while();
    println!("by_ref");
    by_reference();
    println!("drain");
    drained();
    println!("collections");
    collections();
    println!("end");
}

pub fn panic_case_loop_body_panics() {
    let values = [1u8, 2];
    for noisy in (0..3).map(Noisy) {
        println!("{}", values[usize::from(black_box(noisy.0))]);
    }
}

pub fn panic_case_adapter_closure_panics() {
    let mapped = noisy(0..4).into_iter().map(|noisy| {
        if black_box(noisy.0) == 2 {
            panic!("mapped {}", noisy.0);
        }
        (noisy.0, noisy)
    });
    for (value, noisy) in mapped {
        println!("mapped {value} {}", noisy.0);
    }
}

pub fn panic_case_filter_closure_panics() {
    for noisy in noisy(10..14)
        .into_iter()
        .filter(|noisy| black_box(noisy.0) != 12 || panic!("filtered {}", noisy.0))
    {
        println!("filtered {}", noisy.0);
    }
}

pub fn panic_case_take_while_closure_panics() {
    for noisy in noisy(20..24)
        .into_iter()
        .take_while(|noisy| black_box(noisy.0) != 21 || panic!("take_while {}", noisy.0))
    {
        println!("taken {}", noisy.0);
    }
}

pub fn panic_case_skip_while_closure_panics() {
    for noisy in noisy(30..34)
        .into_iter()
        .skip_while(|noisy| black_box(noisy.0) != 31 || panic!("skip_while {}", noisy.0))
    {
        println!("skipped {}", noisy.0);
    }
}

pub fn panic_case_inspect_closure_panics() {
    for noisy in noisy(40..44).into_iter().inspect(|noisy| {
        if black_box(noisy.0) == 41 {
            panic!("inspected {}", noisy.0);
        }
    }) {
        println!("inspected {}", noisy.0);
    }
}

pub fn panic_case_find_closure_panics() {
    let found = noisy(50..54)
        .into_iter()
        .find(|noisy| black_box(noisy.0) == 51 && panic!("found {}", noisy.0));
    println!("unreachable {}", found.is_some());
}

pub fn panic_case_for_each_closure_panics() {
    noisy(60..64).into_iter().for_each(|noisy| {
        if black_box(noisy.0) == 61 {
            panic!("visited {}", noisy.0);
        }
    });
}

pub fn panic_case_fold_closure_panics() {
    let total = noisy(70..74).into_iter().fold(0u8, |total, noisy| {
        if black_box(noisy.0) == 71 {
            panic!("folded {}", noisy.0);
        }
        total + noisy.0
    });
    println!("unreachable {total}");
}

pub fn panic_case_max_by_closure_panics() {
    let largest = noisy(80..84).into_iter().max_by(|left, right| {
        if black_box(right.0) == 82 {
            panic!("compared {} {}", left.0, right.0);
        }
        left.0.cmp(&right.0)
    });
    println!("unreachable {}", largest.is_some());
}

pub fn panic_case_max_by_key_closure_panics() {
    let largest = noisy(90..94).into_iter().max_by_key(|noisy| {
        if black_box(noisy.0) == 92 {
            panic!("keyed {}", noisy.0);
        }
        noisy.0
    });
    println!("unreachable {}", largest.is_some());
}

pub fn panic_case_partition_closure_panics() {
    let (low, high): (Vec<Noisy>, Vec<Noisy>) = noisy(100..105).into_iter().partition(|noisy| {
        if black_box(noisy.0) == 103 {
            panic!("partitioned {}", noisy.0);
        }
        noisy.0 % 2 == 0
    });
    println!("unreachable {} {}", low.len(), high.len());
}

pub fn panic_case_next_if_closure_panics() {
    let mut values = noisy(110..113).into_iter().peekable();
    let first = values.next_if(|noisy| black_box(noisy.0) == 110);
    println!("first {}", first.is_some());
    drop(first);
    let second = values.next_if(|noisy| black_box(noisy.0) == 111 && panic!("next_if {}", noisy.0));
    println!("unreachable {}", second.is_some());
}
