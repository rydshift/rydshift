//! Covers: fixtures::inclusive_ranges, fixtures::ordered_ranges, fixtures::range_bounds,
//! fixtures::range_values.
//! Ranges as values: their fields, read and written; iterated forwards, backwards and by steps,
//! an inclusive one reaching its type's last value; of chars across the surrogate gap, strings
//! and wide integers; cloned, compared, hashed and formatted; `Bound` and `RangeBounds`, generic
//! code taking any range, the crate's own included, and the panics of ranges that name nothing.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fmt::Debug;
use std::ops::{Bound, Range, RangeBounds, RangeFrom, RangeInclusive};

#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
struct Span {
    range: Range<usize>,
}

fn generic<T: Debug>(range: Range<T>, inclusive: RangeInclusive<T>, from: RangeFrom<T>) {
    println!(
        "generic {:?} {:?} {:?} {:?} {:?}",
        range.start,
        range.end,
        inclusive.start(),
        inclusive.end(),
        from.start
    );
}

fn values_and_fields() {
    let span = 3..9;
    println!(
        "fields {} {} {}",
        span.start,
        span.end,
        span.end - span.start
    );
    let mut cursor = 0..4;
    cursor.start += 1;
    cursor.end = 3;
    let mut from = 5..;
    from.start = 6;
    let mut to = ..7;
    to.end = 6;
    let mut to_inclusive = ..=8;
    to_inclusive.end = 7;
    println!(
        "mutated {cursor:?} {:?} {from:?} {:?} {to:?} {to_inclusive:?}",
        cursor.clone().collect::<Vec<_>>(),
        from.clone().take(2).collect::<Vec<_>>()
    );
    let mut forward = 1..6;
    println!("partial {:?} {forward:?} {}", forward.next(), forward.len());
    println!(
        "{:?} {:?} {:?} {}",
        (1..5).rev().collect::<Vec<_>>(),
        (4..10).nth(3),
        (1..10).step_by(3).collect::<Vec<_>>(),
        (1..=5).sum::<i32>()
    );
    let mut inclusive = 1..=3;
    println!(
        "{:?} {:?} {:?} {:?} {inclusive:?}",
        inclusive.next(),
        inclusive.next_back(),
        inclusive.next(),
        inclusive.next()
    );
    println!(
        "inclusive {} {} {:?} {}",
        inclusive.start(),
        inclusive.end(),
        (2..=6).into_inner(),
        inclusive.is_empty()
    );
    println!(
        "{} {:?}",
        (250_u8..=255).count(),
        (253..=u8::MAX).collect::<Vec<u8>>()
    );
    println!(
        "{:?} {:?}",
        (i8::MIN..=-126).rev().collect::<Vec<i8>>(),
        (0..=10).step_by(4).collect::<Vec<_>>()
    );
    let wide: i64 = (i32::MAX - 2..=i32::MAX).map(i64::from).sum();
    println!(
        "{wide} {:?} {:?}",
        (u64::MAX - 1..=u64::MAX).collect::<Vec<_>>(),
        (-2_i128..=1).rev().collect::<Vec<_>>()
    );
    let (low, high) = (5, 4);
    println!(
        "empty {} {} {} {}",
        (low..=high).is_empty(),
        (low..=low).is_empty(),
        (3..3).is_empty(),
        (low..high).is_empty()
    );
    println!(
        "empty values {:?} {:?}",
        (low..high).collect::<Vec<_>>(),
        (low..=high).collect::<Vec<_>>()
    );
    println!("{} {}", (1..=10).contains(&10), (1..10).contains(&10));
}

fn records() {
    let original = 2..5;
    let mut clone = original.clone();
    clone.start = 3;
    let (left, right) = (1..3, 1..3);
    println!(
        "clone {original:?} {clone:?} eq {} {}",
        left == right,
        (1..=3) == (1..=4)
    );
    let ranges = HashMap::from([(1..4, "first"), (5..8, "second")]);
    println!("hash {:?} {:?}", ranges.get(&(1..4)), ranges.get(&(2..4)));
    let value = Span { range: 4..9 };
    println!(
        "derived {value:?} {} {:?}",
        value == value.clone(),
        Span::default()
    );
    println!(
        "all {:?} {:?} {:?} {:?} {:?} {:?}",
        1..2,
        1..=2,
        1..,
        ..2,
        ..=2,
        ..
    );
    println!("pretty {:#?} width {:>12?}", "b".."k", "b".."k");
}

fn elements() {
    let letters: String = ('a'..='e').collect();
    print!(
        "chars {letters} {:?} ",
        ('a'..'e').rev().collect::<Vec<char>>()
    );
    for letter in 'x'..='z' {
        print!("{letter}");
    }
    println!();
    println!(
        "{} {} {}",
        ('b'..='y').contains(&'q'),
        ('b'..'y').contains(&'y'),
        ('1'..='8').contains(&'x')
    );
    let digits = '0'..='9';
    let empty = 'z'..'a';
    println!(
        "bounds {} {} {} {}",
        digits.is_empty(),
        digits.contains(&'5'),
        empty.is_empty(),
        empty.count()
    );
    println!(
        "astral {:?} {}",
        ('\u{ffff}'..='\u{10001}').collect::<Vec<char>>(),
        ('\u{ffff}'..='\u{10001}').contains(&'\u{10000}')
    );
    println!(
        "gap {:?}",
        ('\u{d7fe}'..='\u{e001}')
            .map(|scalar| scalar as u32)
            .collect::<Vec<u32>>()
    );
    let mut open = 'a'..;
    println!("open {:?} {:?}", open.next(), open.nth(2));
    println!(
        "stepped {} {}",
        ('a'..='z').step_by(5).collect::<String>(),
        ('a'..='z').count()
    );
    let words = "b".."k";
    let owned = String::from("ant")..String::from("yak");
    println!(
        "words {} {} {} {} {}",
        words.start,
        words.end,
        words.contains(&"c"),
        owned.contains(&String::from("cat")),
        ("apple".."melon").contains(&"kiwi")
    );
    let ages = BTreeMap::from([("ann", 31), ("bob", 25), ("cy", 40), ("dee", 19)]);
    println!(
        "tree {:?} {:?} {:?}",
        ages.range("b".."d").collect::<Vec<_>>(),
        ages.range("cy"..).collect::<Vec<_>>(),
        ages.range(..="bob").collect::<Vec<_>>()
    );
    generic(
        String::from("ant")..String::from("cat"),
        String::from("dog")..=String::from("fox"),
        String::from("gnu")..,
    );
}

fn described(bound: Bound<&u8>) -> String {
    match bound {
        Bound::Included(value) => format!("from {value}"),
        Bound::Excluded(value) => format!("after {value}"),
        Bound::Unbounded => "open".to_owned(),
    }
}

fn ends<R: RangeBounds<u8>>(range: &R) -> (String, String) {
    (described(range.start_bound()), described(range.end_bound()))
}

fn holds<R: RangeBounds<u8>>(range: R, value: u8) -> bool {
    range.contains(&value)
}

fn holds_index<R: RangeBounds<usize>>(range: R, value: usize) -> bool {
    range.contains(&value)
}

fn drained<R: RangeBounds<usize>>(mut values: Vec<u8>, range: R) -> (Vec<u8>, Vec<u8>) {
    let taken: Vec<u8> = values.drain(range).collect();
    (taken, values)
}

/// A range of the crate's, whose own `contains` disagrees with its bounds.
struct UpTo(usize);

impl RangeBounds<usize> for UpTo {
    fn start_bound(&self) -> Bound<&usize> {
        Bound::Unbounded
    }

    fn end_bound(&self) -> Bound<&usize> {
        Bound::Included(&self.0)
    }

    fn contains<Item>(&self, _item: &Item) -> bool
    where
        usize: PartialOrd<Item>,
        Item: ?Sized + PartialOrd<usize>,
    {
        false
    }
}

struct UpToKey(u8);

/// A range of the crate's whose own `contains` declares its bounds in another order than the
/// trait's, and compares by both.
struct Below(u8);

impl RangeBounds<u8> for Below {
    fn start_bound(&self) -> Bound<&u8> {
        Bound::Unbounded
    }

    fn end_bound(&self) -> Bound<&u8> {
        Bound::Excluded(&self.0)
    }

    fn contains<Item>(&self, item: &Item) -> bool
    where
        Item: ?Sized + PartialOrd<u8>,
        u8: PartialOrd<Item>,
    {
        *item < self.0 && self.0 != *item
    }
}

impl RangeBounds<u8> for UpToKey {
    fn start_bound(&self) -> Bound<&u8> {
        Bound::Unbounded
    }

    fn end_bound(&self) -> Bound<&u8> {
        Bound::Included(&self.0)
    }
}

fn values() -> Vec<u8> {
    vec![10, 20, 30, 40, 50]
}

fn bounds() {
    let start: Bound<u8> = Bound::Excluded(2);
    let copy = start;
    println!(
        "{start:?} {:?} {:?} {} {}",
        Bound::Included(3u8),
        Bound::<u8>::Unbounded,
        start == copy,
        start == Bound::Included(2)
    );
    println!(
        "{:?} {:?}",
        start.map(|value| value * 10),
        start.as_ref().cloned()
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        ends(&(1..4)),
        ends(&(..=7)),
        ends(&(Bound::Excluded(1), Bound::Unbounded)),
        ends(&(3..))
    );
    let pair = (Bound::Excluded(1u8), Bound::Included(4u8));
    println!(
        "{} {} {} {}",
        holds(pair, 1),
        holds(pair, 4),
        holds(2..=2, 2),
        holds_index(UpTo(4), 2)
    );
    println!("{} {}", holds(Below(5), 3), holds(Below(5), 7));
    println!(
        "{} {}",
        pair.contains(&2),
        (Bound::Unbounded, Bound::Excluded(3u8)).contains(&3)
    );
    println!(
        "{:?} {:?}",
        &values()[(Bound::Excluded(0), Bound::Included(2))],
        values().get((Bound::Included(4), Bound::Unbounded))
    );
    println!(
        "{:?}",
        values().get((Bound::Excluded(4), Bound::Excluded(9)))
    );
    println!(
        "{:?} {:?} {:?}",
        drained(values(), (Bound::Included(1), Bound::Excluded(3))),
        drained(values(), 3..),
        drained(values(), UpTo(1))
    );
    let mut spliced = values();
    let removed: Vec<u8> = spliced
        .splice((Bound::Excluded(0), Bound::Excluded(2)), [7, 8, 9])
        .collect();
    let mut deque = VecDeque::from(values());
    let front: Vec<u8> = deque
        .drain((Bound::Unbounded, Bound::Included(1)))
        .collect();
    println!("{removed:?} {spliced:?} {front:?} {deque:?}");
    let mut text = String::from("héllo");
    let taken: String = text.drain((Bound::Excluded(2), Bound::Unbounded)).collect();
    println!(
        "{taken:?} {text:?} {:?}",
        &"héllo"[(Bound::Included(1), Bound::Excluded(3))]
    );
    let map: BTreeMap<u8, char> = [(1, 'a'), (2, 'b'), (3, 'c'), (4, 'd')]
        .into_iter()
        .collect();
    println!(
        "{:?}",
        map.range((Bound::Excluded(1), Bound::Included(3)))
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        map.range((Bound::Excluded(2), Bound::Unbounded))
            .collect::<Vec<_>>()
    );
    let set: BTreeSet<u8> = (1..=6).collect();
    println!(
        "{:?}",
        set.range((Bound::Excluded(4), Bound::Excluded(6)))
            .collect::<Vec<_>>()
    );
    println!("{:?}", map.range(UpToKey(2)).collect::<Vec<_>>());
}

/// A range's fields written out of the order its struct declares them in, each evaluated where it
/// is written and kept in its own field; and ranges updated from another, in place and made anew.
fn written_order() {
    let mut order = Vec::new();
    let mut next = |name: &'static str, value: i32| {
        order.push(name);
        value
    };
    let range = std::ops::Range {
        end: next("end", 9),
        start: next("start", 2),
    };
    println!("{range:?} {order:?}");
    let base = 1..5;
    let updated = std::ops::Range { end: 7, ..base };
    let made = std::ops::Range {
        start: 0,
        ..base.clone()
    };
    println!("{updated:?} {made:?} {base:?}");
}

pub fn main() {
    values_and_fields();
    records();
    elements();
    bounds();
    written_order();
}

pub fn panic_case_range_from_overflow() {
    let mut range = (u8::MAX - 1)..;
    let _ = range.next();
    let _ = range.next();
}

pub fn panic_case_pair_end_past_length() {
    let _ = &values()[(Bound::Excluded(1), Bound::Excluded(9))];
}

pub fn panic_case_pair_start_past_end() {
    let _ = &values()[(Bound::Excluded(3), Bound::Excluded(3))];
}

pub fn panic_case_pair_drain_start_past_length() {
    let _ = values().drain((Bound::Included(7), Bound::Included(4)));
}

pub fn panic_case_tree_equal_excluded() {
    let map: BTreeMap<u8, u8> = [(1, 1)].into_iter().collect();
    let _ = map.range((Bound::Excluded(1), Bound::Excluded(1)));
}

pub fn panic_case_tree_start_past_end() {
    let set: BTreeSet<u8> = [1].into_iter().collect();
    let _ = set.range((Bound::Excluded(3), Bound::Included(2)));
}
