//! What the standard library's sequences drop: `iter::repeat` and `iter::repeat_n` the value
//! they repeat, a vector's, a hash map's and a hash set's iterator what is left in it, and a
//! collection into an `Option` or a `Result` what it gathered once an item stops it.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

#[derive(Debug)]
struct Noisy {
    name: &'static str,
    panic: bool,
}

impl Noisy {
    fn quiet(name: &'static str) -> Self {
        Self { name, panic: false }
    }

    fn panicking(name: &'static str) -> Self {
        Self { name, panic: true }
    }
}

impl Clone for Noisy {
    fn clone(&self) -> Self {
        println!("clone {}", self.name);
        Self {
            name: self.name,
            panic: false,
        }
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panic {
            panic!("drop {} panics", self.name);
        }
    }
}

impl PartialEq for Noisy {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Noisy {}

impl PartialOrd for Noisy {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Noisy {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.name.cmp(other.name)
    }
}

impl std::hash::Hash for Noisy {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

#[expect(
    clippy::manual_repeat_n,
    reason = "the fixture holds what repeat drops under take"
)]
fn repeats() {
    let taken: Vec<Noisy> = std::iter::repeat(Noisy::quiet("repeated"))
        .take(2)
        .collect();
    println!("repeat gave {}", taken.len());
    drop(taken);
    let none: Vec<Noisy> = std::iter::repeat_n(Noisy::quiet("repeated none"), 0).collect();
    println!("repeat_n of none gave {}", none.len());
    let all: Vec<Noisy> = std::iter::repeat_n(Noisy::quiet("repeated thrice"), 3).collect();
    println!("repeat_n gave {}", all.len());
    drop(all);
    let mut some = std::iter::repeat_n(Noisy::quiet("repeated partly"), 3);
    let first = some.next();
    println!("repeat_n began with {}", first.is_some());
    drop(some);
    println!("repeat_n dropped");
    drop(first);
    let counted = std::iter::repeat_n(Noisy::quiet("repeated counted"), 3).count();
    println!("repeat_n counted {counted}");
    let last = std::iter::repeat_n(Noisy::quiet("repeated last"), 3).last();
    println!("repeat_n last is {}", last.is_some());
    drop(last);
    let mut skipped = std::iter::repeat_n(Noisy::quiet("repeated skipped past"), 2);
    let beyond = skipped.nth(5);
    println!("repeat_n past its end gave {}", beyond.is_some());
    drop(skipped);
    let taken = std::iter::repeat(Noisy::quiet("repeated under take")).take(1);
    println!("repeat taken");
    drop(taken);
}

fn iterators() {
    let mut values = vec![
        Noisy::quiet("vec first"),
        Noisy::quiet("vec second"),
        Noisy::quiet("vec third"),
    ]
    .into_iter();
    let first = values.next();
    println!(
        "vec iterator gave {}",
        first.as_ref().map_or("none", |value| value.name)
    );
    drop(values);
    println!("vec iterator dropped");
    drop(first);
    let mut map = HashMap::new();
    map.insert(1, Noisy::quiet("map only value"));
    let iterator = map.into_iter();
    println!("map iterator made");
    drop(iterator);
    let mut set = HashSet::new();
    set.insert(Noisy::quiet("set only element"));
    let mut iterator = set.into_iter();
    let taken = iterator.next();
    println!("set iterator gave {}", taken.is_some());
    drop(iterator);
    drop(taken);
    let mut map = HashMap::new();
    map.insert(1, Noisy::quiet("map value left"));
    let mut iterator = map.into_iter();
    drop(iterator.next());
    println!("map iterator emptied");
    drop(iterator);
}

fn items(stop_at: usize) -> impl Iterator<Item = Option<Noisy>> {
    ["gathered first", "gathered second", "never reached"]
        .into_iter()
        .enumerate()
        .map(move |(index, name)| (index != stop_at).then(|| Noisy::quiet(name)))
}

fn results(stop_at: usize) -> impl Iterator<Item = Result<Noisy, Noisy>> {
    ["gathered first", "gathered second", "never reached"]
        .into_iter()
        .enumerate()
        .map(move |(index, name)| {
            if index == stop_at {
                Err(Noisy::quiet("stopping error"))
            } else {
                Ok(Noisy::quiet(name))
            }
        })
}

fn keyed(stop_at: u8) -> impl Iterator<Item = Option<(u8, Noisy)>> {
    [
        (0, "gathered first"),
        (1, "gathered second"),
        (2, "never reached"),
    ]
    .into_iter()
    .map(move |(index, name)| (index != stop_at).then(|| (index, Noisy::quiet(name))))
}

fn collections() {
    let stopped: Option<VecDeque<Noisy>> = items(2).collect();
    println!("deque stopped {}", stopped.is_none());
    let stopped: Option<BinaryHeap<Noisy>> = items(2).collect();
    println!("heap stopped {}", stopped.is_none());
    let stopped: Option<BTreeSet<Noisy>> = items(2).collect();
    println!("tree set stopped {}", stopped.is_none());
    let stopped: Option<BTreeMap<u8, Noisy>> = keyed(2).collect();
    println!("tree map stopped {}", stopped.is_none());
    let stopped: Option<HashSet<Noisy>> = items(1).collect();
    println!("hash set stopped {}", stopped.is_none());
    let stopped: Option<HashMap<u8, Noisy>> = keyed(1).collect();
    println!("hash map stopped {}", stopped.is_none());
    let full: Option<VecDeque<Noisy>> = items(3).collect();
    println!("deque gathered {}", full.as_ref().map_or(0, VecDeque::len));
    drop(full);
    let stopped: Result<VecDeque<Noisy>, Noisy> = results(2).collect();
    println!("deque result stopped {}", stopped.is_err());
    drop(stopped);
    let stopped: Result<BTreeSet<Noisy>, Noisy> = results(2).collect();
    println!("tree set result stopped {}", stopped.is_err());
    drop(stopped);
    let stopped: Result<HashSet<Noisy>, Noisy> = results(1).collect();
    println!("hash set result stopped {}", stopped.is_err());
    drop(stopped);
    let full: Result<BinaryHeap<Noisy>, Noisy> = results(3).collect();
    println!(
        "heap result gathered {}",
        full.as_ref().map_or(0, BinaryHeap::len)
    );
    drop(full);
}

pub fn main() {
    repeats();
    iterators();
    collections();
}

pub fn panic_case_repeat_n_of_none_drop_panics() {
    let _none: Vec<Noisy> =
        std::iter::repeat_n(Noisy::panicking("repeated none panics"), 0).collect();
}

#[expect(
    clippy::manual_repeat_n,
    reason = "the fixture holds what repeat drops under take"
)]
pub fn panic_case_repeat_dropped_value_panics() {
    let taken: Vec<Noisy> = std::iter::repeat(Noisy::panicking("repeated value panics"))
        .take(1)
        .collect();
    println!("took {}", taken.len());
}

pub fn panic_case_vec_iterator_rest_drop_panics() {
    let mut values = vec![
        Noisy::quiet("vec taken"),
        Noisy::panicking("vec left panics"),
        Noisy::quiet("vec left after"),
    ]
    .into_iter();
    let _first = values.next();
    drop(values);
}

pub fn panic_case_map_iterator_rest_drop_panics() {
    let mut map = HashMap::new();
    map.insert(1, Noisy::panicking("map left panics"));
    let iterator = map.into_iter();
    drop(iterator);
}

pub fn panic_case_option_collect_gathered_drop_panics() {
    let items = [
        Some(Noisy::panicking("gathered panics")),
        Some(Noisy::quiet("gathered after")),
        None,
    ];
    let _stopped: Option<VecDeque<Noisy>> = items.into_iter().collect();
}

pub fn panic_case_result_collect_iterator_panics() {
    let items =
        ["gathered before", "panicking item"]
            .into_iter()
            .map(|name| -> Result<Noisy, Noisy> {
                if name == "panicking item" {
                    panic!("the iterator panics");
                }
                Ok(Noisy::quiet(name))
            });
    let _stopped: Result<BTreeSet<Noisy>, Noisy> = items.collect();
}

pub fn panic_case_repeat_last_is_infinite() {
    let _last = std::iter::repeat(Noisy::quiet("repeated forever")).last();
}
