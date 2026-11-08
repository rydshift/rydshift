//! Covers: fixtures::std_drop_options, fixtures::std_drop_sequences.
//! What the standard library's options and sequences drop: `insert` the old payload,
//! `get_or_insert` the value it does not insert, a `Result`'s or `Option`'s iterator its payload,
//! `unwrap` and `expect` the other half as they panic, `unwrap_or_default` the error; `repeat`
//! and `repeat_n` the value they repeat, a vector's and a hash collection's iterator what is
//! left in it, and a collection into an `Option` or a `Result` what it gathered once stopped.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

use crate::kit::Brittle;

struct PanickingDefault;

impl Default for PanickingDefault {
    fn default() -> Self {
        panic!("making the default panics");
    }
}

fn unwrap_default<Value: Default, Error>(result: Result<Value, Error>) -> Value {
    result.unwrap_or_default()
}

fn quiet(name: &'static str) -> Brittle {
    Brittle::quiet(name)
}

fn failed(error: Brittle) -> Result<Brittle, Brittle> {
    Err(error)
}

fn succeeded(value: Brittle) -> Result<Brittle, Brittle> {
    Ok(value)
}

fn options() {
    let mut replaced = Some(quiet("insert old"));
    println!(
        "inserted {}",
        replaced.insert(quiet("insert replacement")).name
    );
    drop(replaced);
    let mut occupied = Some(quiet("held"));
    println!("kept {}", occupied.get_or_insert(quiet("unused")).name);
    drop(occupied);
    let mut vacant = None;
    println!("made {}", vacant.get_or_insert(quiet("inserted")).name);
    drop(vacant);
    drop(failed(quiet("result error")).into_iter());
    drop(succeeded(quiet("result value")).into_iter());
    drop(Some(quiet("option iterator value")).into_iter());
    println!("iterators dropped");
    drop(unwrap_default(failed(quiet("unwrap default error"))));
}

#[expect(clippy::manual_repeat_n, reason = "what `repeat` drops under `take`")]
fn repeats() {
    let taken: Vec<Brittle> = std::iter::repeat(quiet("repeated")).take(2).collect();
    println!("repeat gave {}", taken.len());
    drop(taken);
    let none: Vec<Brittle> = std::iter::repeat_n(quiet("repeated none"), 0).collect();
    let all: Vec<Brittle> = std::iter::repeat_n(quiet("repeated thrice"), 3).collect();
    println!("repeat_n gave {} {}", none.len(), all.len());
    drop(all);
    let mut some = std::iter::repeat_n(quiet("repeated partly"), 3);
    let first = some.next();
    drop(some);
    println!("repeat_n dropped, began with {}", first.is_some());
    drop(first);
    println!(
        "repeat_n counted {}",
        std::iter::repeat_n(quiet("repeated counted"), 3).count()
    );
    println!(
        "repeat_n last {}",
        std::iter::repeat_n(quiet("repeated last"), 3)
            .last()
            .is_some()
    );
    let mut skipped = std::iter::repeat_n(quiet("repeated skipped past"), 2);
    println!("repeat_n past its end gave {}", skipped.nth(5).is_some());
    drop(skipped);
    drop(std::iter::repeat(quiet("repeated under take")).take(1));
}

fn iterators() {
    let mut values = vec![quiet("vec first"), quiet("vec second"), quiet("vec third")].into_iter();
    let first = values.next();
    drop(values);
    println!(
        "vec iterator dropped after {:?}",
        first.as_ref().map(|value| value.name)
    );
    drop(first);
    drop(HashMap::from([(1, quiet("map only value"))]).into_iter());
    let mut iterator = HashSet::from([quiet("set only element")]).into_iter();
    let taken = iterator.next();
    drop(iterator);
    println!("set iterator gave {}", taken.is_some());
    drop(taken);
    let mut iterator = HashMap::from([(1, quiet("map value left"))]).into_iter();
    drop(iterator.next());
    println!("map iterator emptied");
}

const NAMES: [&str; 3] = ["gathered first", "gathered second", "never reached"];

fn items(stop_at: usize) -> impl Iterator<Item = Option<Brittle>> {
    NAMES
        .into_iter()
        .enumerate()
        .map(move |(index, name)| (index != stop_at).then(|| quiet(name)))
}

fn results(stop_at: usize) -> impl Iterator<Item = Result<Brittle, Brittle>> {
    NAMES.into_iter().enumerate().map(move |(index, name)| {
        if index == stop_at {
            Err(quiet("stopping error"))
        } else {
            Ok(quiet(name))
        }
    })
}

fn keyed(stop_at: usize) -> impl Iterator<Item = Option<(usize, Brittle)>> {
    NAMES
        .into_iter()
        .enumerate()
        .map(move |(index, name)| (index != stop_at).then(|| (index, quiet(name))))
}

fn collections() {
    let deque: Option<VecDeque<Brittle>> = items(2).collect();
    let heap: Option<BinaryHeap<Brittle>> = items(2).collect();
    let tree_set: Option<BTreeSet<Brittle>> = items(2).collect();
    let tree_map: Option<BTreeMap<usize, Brittle>> = keyed(2).collect();
    let hash_set: Option<HashSet<Brittle>> = items(1).collect();
    let hash_map: Option<HashMap<usize, Brittle>> = keyed(1).collect();
    println!(
        "stopped {} {} {} {} {} {}",
        deque.is_none(),
        heap.is_none(),
        tree_set.is_none(),
        tree_map.is_none(),
        hash_set.is_none(),
        hash_map.is_none()
    );
    let full: Option<VecDeque<Brittle>> = items(3).collect();
    println!("deque gathered {}", full.as_ref().map_or(0, VecDeque::len));
    drop(full);
    let deque: Result<VecDeque<Brittle>, Brittle> = results(2).collect();
    println!("deque result stopped {}", deque.is_err());
    drop(deque);
    let tree_set: Result<BTreeSet<Brittle>, Brittle> = results(2).collect();
    println!("tree set result stopped {}", tree_set.is_err());
    drop(tree_set);
    let hash_set: Result<HashSet<Brittle>, Brittle> = results(1).collect();
    println!("hash set result stopped {}", hash_set.is_err());
    drop(hash_set);
    let full: Result<BinaryHeap<Brittle>, Brittle> = results(3).collect();
    println!(
        "heap result gathered {}",
        full.as_ref().map_or(0, BinaryHeap::len)
    );
}

pub fn main() {
    options();
    repeats();
    iterators();
    collections();
}

pub fn panic_case_insert_old_drop() {
    let mut occupied = Some(Brittle::panicking("insert old panics"));
    let _ = occupied.insert(quiet("insert replacement while unwinding"));
}

pub fn panic_case_get_or_insert_drop() {
    let mut occupied = Some(quiet("held while unwinding"));
    let _ = occupied.get_or_insert(Brittle::panicking("unused panics"));
}

pub fn panic_case_result_into_iter_error_drop() {
    let _iterator = failed(Brittle::panicking("result error panics")).into_iter();
}

pub fn panic_case_option_into_iter_payload_drop() {
    drop(Some(Brittle::panicking("option iterator payload panics")).into_iter());
}

pub fn panic_case_unwrap_drops_error() {
    let _ = failed(quiet("unwrap error while unwinding")).unwrap();
}

pub fn panic_case_expect_drops_error() {
    let _ = failed(quiet("expect error while unwinding")).expect("expected a value");
}

pub fn panic_case_unwrap_err_drops_value() {
    let _ = succeeded(quiet("unwrap err value while unwinding")).unwrap_err();
}

pub fn panic_case_expect_err_drops_value() {
    let _ = succeeded(quiet("expect err value while unwinding")).expect_err("expected an error");
}

pub fn panic_case_unwrap_default_making_value() {
    let _value = unwrap_default(Err::<PanickingDefault, Brittle>(quiet(
        "error while making default",
    )));
}

pub fn panic_case_unwrap_default_error_drop() {
    let _value = unwrap_default(failed(Brittle::panicking("unwrap default error panics")));
}

pub fn panic_case_repeat_n_of_none_drop() {
    let _none: Vec<Brittle> =
        std::iter::repeat_n(Brittle::panicking("repeated none panics"), 0).collect();
}

#[expect(clippy::manual_repeat_n, reason = "what `repeat` drops under `take`")]
pub fn panic_case_repeat_dropped_value() {
    let taken: Vec<Brittle> = std::iter::repeat(Brittle::panicking("repeated value panics"))
        .take(1)
        .collect();
    println!("took {}", taken.len());
}

pub fn panic_case_vec_iterator_rest_drop() {
    let mut values = vec![
        quiet("vec taken"),
        Brittle::panicking("vec left panics"),
        quiet("vec left after"),
    ]
    .into_iter();
    let _first = values.next();
    drop(values);
}

pub fn panic_case_map_iterator_rest_drop() {
    drop(HashMap::from([(1, Brittle::panicking("map left panics"))]).into_iter());
}

pub fn panic_case_option_collect_gathered_drop() {
    let items = [
        Some(Brittle::panicking("gathered panics")),
        Some(quiet("gathered after")),
        None,
    ];
    let _stopped: Option<VecDeque<Brittle>> = items.into_iter().collect();
}

pub fn panic_case_result_collect_iterator() {
    let items =
        ["gathered before", "panicking item"]
            .into_iter()
            .map(|name| -> Result<Brittle, Brittle> {
                if name == "panicking item" {
                    panic!("the iterator panics");
                }
                Ok(quiet(name))
            });
    let _stopped: Result<BTreeSet<Brittle>, Brittle> = items.collect();
}

pub fn panic_case_repeat_last_is_infinite() {
    let _last = std::iter::repeat(quiet("repeated forever")).last();
}
