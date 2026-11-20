//! Where the library's defaults and the collections that consume an iterator call its own `next`,
//! `next_back` and `size_hint`: the iterator here writes only those, notes where each is called,
//! and leaves every other method Rust's.

use std::cell::RefCell;
use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::io;
use std::ops::Try;
use std::panic::Location;
use std::rc::Rc;

use super::super::record;

type Log = Rc<RefCell<Vec<(&'static str, &'static Location<'static>)>>>;

/// An iterator that notes where its `next`, `next_back` and `size_hint` are called.
struct Plain {
    items: std::vec::IntoIter<u32>,
    log: Log,
}

impl Plain {
    #[track_caller]
    fn note(&self, method: &'static str) {
        self.log.borrow_mut().push((method, Location::caller()));
    }
}

impl Iterator for Plain {
    type Item = u32;
    #[track_caller]
    fn next(&mut self) -> Option<u32> {
        self.note("next");
        self.items.next()
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.note("size_hint");
        self.items.size_hint()
    }
}

impl DoubleEndedIterator for Plain {
    #[track_caller]
    fn next_back(&mut self) -> Option<u32> {
        self.note("next_back");
        self.items.next_back()
    }
}

/// Its items as characters, for the consumers of characters.
struct Chars(Plain);

impl Iterator for Chars {
    type Item = char;
    #[track_caller]
    fn next(&mut self) -> Option<char> {
        self.0.next().and_then(|value| char::from_digit(value, 10))
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// Its items as pairs, for the consumers of pairs.
struct Pairs(Plain);

impl Iterator for Pairs {
    type Item = (u32, u32);
    #[track_caller]
    fn next(&mut self) -> Option<(u32, u32)> {
        self.0.next().map(|value| (value, value))
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// Its items as strings, for the strings that take the first one they are given.
struct Strings(Plain);

impl Iterator for Strings {
    type Item = String;
    #[track_caller]
    fn next(&mut self) -> Option<String> {
        self.0.next().map(|value| value.to_string())
    }
}

/// Its items as owned cows of text, the same.
struct Cows(Plain);

impl Iterator for Cows {
    type Item = Cow<'static, str>;
    #[track_caller]
    fn next(&mut self) -> Option<Cow<'static, str>> {
        self.0.next().map(|value| Cow::Owned(value.to_string()))
    }
}

/// Its items as results, for the consumers that collect them.
struct Results(Plain);

impl Iterator for Results {
    type Item = Result<u32, ()>;
    #[track_caller]
    fn next(&mut self) -> Option<Result<u32, ()>> {
        self.0.next().map(Ok)
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// Results whose own `try_fold` notes where it is called, for the shunt that collects them.
struct FoldedResults(Plain);

impl Iterator for FoldedResults {
    type Item = Result<u32, ()>;
    fn next(&mut self) -> Option<Result<u32, ()>> {
        self.0.items.next().map(Ok)
    }
    #[track_caller]
    fn try_fold<B, F, R>(&mut self, init: B, mut fold: F) -> R
    where
        F: FnMut(B, Result<u32, ()>) -> R,
        R: Try<Output = B>,
    {
        self.0.note("try_fold");
        let mut accumulated = init;
        while let Some(value) = self.0.items.next() {
            accumulated = fold(accumulated, Ok(value))?;
        }
        R::from_output(accumulated)
    }
}

/// Pairs whose own `fold` notes where it is called, for the tuple of collections that unzips them.
struct FoldedPairs(Plain);

impl Iterator for FoldedPairs {
    type Item = (u32, u32);
    fn next(&mut self) -> Option<(u32, u32)> {
        self.0.items.next().map(|value| (value, value))
    }
    #[track_caller]
    fn fold<B, F>(self, init: B, mut fold: F) -> B
    where
        F: FnMut(B, (u32, u32)) -> B,
    {
        self.0.note("fold");
        self.0.items.map(|value| (value, value)).fold(init, &mut fold)
    }
}

/// Runs `run` of a fresh iterator that notes into `log`: whether it knows it.
fn called(run: &str, log: &Log) -> bool {
    let plain = || Plain { items: vec![1, 2, 3, 4, 5, 6].into_iter(), log: Rc::clone(log) };
    match run {
        "fold" => {
            let _answer = plain().fold(0, u32::wrapping_add);
        }
        "try_fold" => {
            let _answer = plain().try_fold(0_u32, u32::checked_add);
        }
        "nth" => {
            let _answer = plain().nth(2);
        }
        "reduce" => {
            let _answer = plain().reduce(u32::wrapping_add);
        }
        "try_reduce" => {
            let _answer = plain().try_reduce(|left, right| left.checked_add(right));
        }
        "is_sorted" => {
            let _answer = plain().is_sorted();
        }
        "cmp_rhs" => {
            let _answer = vec![1_u32, 2].into_iter().cmp(plain());
        }
        "rfold" => {
            let _answer = plain().rfold(0, u32::wrapping_add);
        }
        "try_rfold" => {
            let _answer = plain().try_rfold(0_u32, u32::checked_add);
        }
        "nth_back" => {
            let _answer = plain().nth_back(2);
        }
        "collect_vec" => {
            let _answer = plain().collect::<Vec<u32>>();
        }
        "extend_vec" => {
            let mut held = vec![0_u32];
            held.extend(plain());
        }
        "extend_vec_deque" => {
            let mut held = VecDeque::new();
            held.extend(plain());
        }
        "collect_strings" => {
            let _answer = Strings(plain()).collect::<String>();
        }
        "collect_cows" => {
            let _answer = Cows(plain()).collect::<String>();
        }
        "extend_hash_map" => {
            let mut held = HashMap::new();
            held.extend(Pairs(plain()));
        }
        "extend_string" => {
            let mut held = String::new();
            held.extend(Chars(plain()));
        }
        "unzip" => {
            let _answer = Pairs(plain()).unzip::<u32, u32, Vec<u32>, Vec<u32>>();
        }
        "unzip_folded" => {
            let _answer = FoldedPairs(plain()).unzip::<u32, u32, Vec<u32>, Vec<u32>>();
        }
        "collect_result" => {
            let _answer = Results(plain()).collect::<Result<Vec<u32>, ()>>();
        }
        "collect_folded_result" => {
            let _answer = FoldedResults(plain()).collect::<Result<Vec<u32>, ()>>();
        }
        _ => return false,
    }
    true
}

/// Where `run` calls `inner` for the `occurrence`th time, counting each distinct site once.
fn site(run: &str, inner: &str, occurrence: usize) -> io::Result<String> {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    if !called(run, &log) {
        return Err(io::Error::other(format!("the oracle runs no `{run}`")));
    }
    let found = log.borrow().iter()
        // A call of the library's, or of a crate compiled into it, as `HashMap`'s `hashbrown`.
        .filter(|(noted, location)| *noted == inner && !location.file().ends_with(file!()))
        .map(|(_, location)| *location)
        .fold(Vec::new(), |mut distinct: Vec<&'static Location<'static>>, location| {
            if !distinct.iter().any(|known| known.to_string() == location.to_string()) {
                distinct.push(location);
            }
            distinct
        });
    found
        .get(occurrence)
        .map(|location| super::super::written(location))
        .ok_or_else(|| io::Error::other(format!("`{run}` calls `{inner}` at no site {occurrence}")))
}

/// Each site: its field, the run that reaches it, the method it calls, and which of that run's
/// sites of the method it is.
const SITES: &[(&str, &str, &str, usize)] = &[
    ("iteratorFoldNext", "fold", "next", 0),
    ("iteratorTryFoldNext", "try_fold", "next", 0),
    ("iteratorNthNext", "nth", "next", 1),
    ("iteratorReduceNext", "reduce", "next", 0),
    ("iteratorTryReduceNext", "try_reduce", "next", 0),
    ("iteratorIsSortedByNext", "is_sorted", "next", 0),
    ("iteratorCompareOtherNext", "cmp_rhs", "next", 0),
    ("iteratorCompareRestNext", "cmp_rhs", "next", 1),
    ("iteratorRfoldNextBack", "rfold", "next_back", 0),
    ("iteratorTryRfoldNextBack", "try_rfold", "next_back", 0),
    ("iteratorNthBackNextBack", "nth_back", "next_back", 1),
    ("vecFromIterNext", "collect_vec", "next", 0),
    ("vecFromIterSizeHint", "collect_vec", "size_hint", 0),
    ("vecExtendNext", "extend_vec", "next", 0),
    ("vecExtendSizeHint", "extend_vec", "size_hint", 0),
    ("vecDequeExtendNext", "extend_vec_deque", "next", 0),
    ("vecDequeExtendSizeHint", "extend_vec_deque", "size_hint", 0),
    ("vecDequeExtendHeldNext", "extend_vec_deque", "next", 1),
    ("stringExtendSizeHint", "extend_string", "size_hint", 0),
    ("hashMapExtendSizeHint", "extend_hash_map", "size_hint", 0),
    ("stringFromStringsNext", "collect_strings", "next", 0),
    ("stringFromCowsNext", "collect_cows", "next", 0),
    ("iteratorUnzipSizeHint", "unzip", "size_hint", 0),
    ("iteratorUnzipFold", "unzip_folded", "fold", 0),
    ("genericShuntSizeHint", "collect_result", "size_hint", 0),
    ("genericShuntTryFoldTryFold", "collect_folded_result", "try_fold", 0),
];

pub(super) fn record_consumed_sites() -> io::Result<()> {
    for &(name, run, inner, occurrence) in SITES {
        record(name, site(run, inner, occurrence))?;
    }
    Ok(())
}
