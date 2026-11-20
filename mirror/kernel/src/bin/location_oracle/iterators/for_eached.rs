//! Where the library's consumers call an iterator's own `for_each`, and the `size_hint` the tuple
//! of collections and a map ask before it: the iterator here writes those two, notes where each is
//! called, and leaves every other method Rust's.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, LinkedList};
use std::io;
use std::panic::Location;
use std::path::PathBuf;
use std::rc::Rc;

use super::super::record;
use super::consumed::{Log, site_in};

/// Yields what it holds, noting where its own `size_hint` and `for_each` are called.
struct ForEached<T> {
    items: std::vec::IntoIter<T>,
    log: Log,
}

impl<T> ForEached<T> {
    #[track_caller]
    fn note(&self, method: &'static str) {
        self.log.borrow_mut().push((method, Location::caller()));
    }
}

impl<T> Iterator for ForEached<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.items.next()
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.note("size_hint");
        self.items.size_hint()
    }
    #[track_caller]
    fn for_each<F: FnMut(T)>(self, visit: F) {
        self.note("for_each");
        self.items.for_each(visit);
    }
}

/// Runs `run` of a fresh iterator that notes into `log`: whether it knows it.
fn called(run: &str, log: &Log) -> bool {
    fn of<T>(items: Vec<T>, log: &Log) -> ForEached<T> {
        ForEached {
            items: items.into_iter(),
            log: Rc::clone(log),
        }
    }
    let pairs = || of(vec![(1_u32, 2_u32), (3, 4)], log);
    match run {
        "unzip" => {
            let _answer = pairs().unzip::<u32, u32, Vec<u32>, Vec<u32>>();
        }
        "collect_unit" => {
            let () = of(vec![(), ()], log).collect();
        }
        "extend_unit" => {
            let mut held = ();
            held.extend(of(vec![(), ()], log));
        }
        "extend_chars" => {
            let mut held = String::new();
            held.extend(of(vec!['a', 'b'], log));
        }
        "extend_strs" => {
            let mut held = String::new();
            held.extend(of(vec!["a", "b"], log));
        }
        "extend_boxes" => {
            let mut held = String::new();
            held.extend(of(vec![Box::<str>::from("a")], log));
        }
        "extend_strings" => {
            let mut held = String::new();
            held.extend(of(vec![String::from("a")], log));
        }
        "extend_cows" => {
            let mut held = String::new();
            held.extend(of(vec![Cow::Borrowed("a")], log));
        }
        "extend_hash_map" => {
            let mut held = HashMap::new();
            held.extend(pairs());
        }
        "extend_held_hash_map" => {
            let mut held = HashMap::from([(0_u32, 0_u32)]);
            held.extend(pairs());
        }
        "extend_btree_map" => {
            let mut held = BTreeMap::new();
            held.extend(pairs());
        }
        "extend_btree_set" => {
            let mut held = BTreeSet::new();
            held.extend(of(vec![1_u32, 2], log));
        }
        "extend_linked_list" => {
            let mut held = LinkedList::new();
            held.extend(of(vec![1_u32, 2], log));
        }
        "extend_path_buf" => {
            let mut held = PathBuf::new();
            held.extend(of(vec!["a", "b"], log));
        }
        _ => return false,
    }
    true
}

/// Each site: its field, the run that reaches it, the method it calls, and which of that run's
/// sites of the method it is.
const SITES: &[(&str, &str, &str, usize)] = &[
    ("tupleExtendSizeHint", "unzip", "size_hint", 0),
    ("tupleExtendForEach", "unzip", "for_each", 0),
    ("unitExtendForEach", "extend_unit", "for_each", 0),
    ("unitFromIterForEach", "collect_unit", "for_each", 0),
    ("stringExtendCharsForEach", "extend_chars", "for_each", 0),
    ("stringExtendStrsForEach", "extend_strs", "for_each", 0),
    ("stringExtendBoxesForEach", "extend_boxes", "for_each", 0),
    (
        "stringExtendStringsForEach",
        "extend_strings",
        "for_each",
        0,
    ),
    ("stringExtendCowsForEach", "extend_cows", "for_each", 0),
    ("hashMapExtendForEach", "extend_hash_map", "for_each", 0),
    (
        "hashMapExtendHalfSizeHint",
        "extend_held_hash_map",
        "size_hint",
        0,
    ),
    ("btreeMapExtendForEach", "extend_btree_map", "for_each", 0),
    ("btreeSetExtendForEach", "extend_btree_set", "for_each", 0),
    (
        "linkedListExtendForEach",
        "extend_linked_list",
        "for_each",
        0,
    ),
    ("pathBufExtendForEach", "extend_path_buf", "for_each", 0),
];

pub(super) fn record_for_each_sites() -> io::Result<()> {
    for &(name, run, inner, occurrence) in SITES {
        record(name, site_in(called, run, inner, occurrence))?;
    }
    Ok(())
}
