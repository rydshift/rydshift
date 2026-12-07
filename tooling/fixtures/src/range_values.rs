use std::collections::HashMap;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
struct Span {
    range: Range<usize>,
}

fn generic_range<T: std::fmt::Debug>(range: Range<T>) {
    println!("generic = {:?} {:?}", range.start, range.end);
}

fn generic_inclusive<T: std::fmt::Debug>(range: std::ops::RangeInclusive<T>) {
    println!("generic inclusive = {:?} {:?}", range.start(), range.end());
}

fn generic_from<T: std::fmt::Debug>(range: std::ops::RangeFrom<T>) {
    println!("generic from = {:?}", range.start);
}

fn fields() {
    let span = 3..9;
    println!(
        "fields = {} {} {}",
        span.start,
        span.end,
        span.end - span.start
    );
    let mut cursor = 0..4;
    cursor.start += 1;
    cursor.end = 3;
    println!(
        "mutated = {:?} {:?}",
        cursor,
        cursor.clone().collect::<Vec<_>>()
    );

    let mut from = 5..;
    from.start = 6;
    println!(
        "from = {} {:?}",
        from.start,
        from.clone().take(2).collect::<Vec<_>>()
    );
    let mut to = ..7;
    to.end = 6;
    let mut to_inclusive = ..=8;
    to_inclusive.end = 7;
    println!("unbounded = {:?} {:?} {:?}", from, to, to_inclusive);
}

fn iterators() {
    let mut forward = 1..6;
    println!(
        "partial = {:?} {:?} {}",
        forward.next(),
        forward,
        forward.len()
    );
    println!("rev = {:?}", (1..5).rev().collect::<Vec<_>>());
    println!("nth = {:?}", (4..10).nth(3));
    println!("step = {:?}", (1..10).step_by(3).collect::<Vec<_>>());
    println!("sum = {}", (1..=5).sum::<i32>());

    let mut inclusive = 2..=3;
    println!("inclusive first = {:?} {:?}", inclusive.next(), inclusive);
    println!(
        "inclusive last = {:?} {} {} {}",
        inclusive.next(),
        inclusive.start(),
        inclusive.end(),
        inclusive.is_empty()
    );
    println!(
        "inclusive bounds = {} {} {:?}",
        (2..=6).start(),
        (2..=6).end(),
        (2..=6).into_inner()
    );
}

fn records() {
    let original = 2..5;
    let mut clone = original.clone();
    clone.start = 3;
    println!("clone = {:?} {:?}", original, clone);
    let equal_left = 1..3;
    let equal_right = 1..3;
    println!("eq = {} {}", equal_left == equal_right, (1..=3) == (1..=4));

    let mut ranges = HashMap::new();
    ranges.insert(1..4, "first");
    ranges.insert(5..8, "second");
    println!("hash = {:?} {:?}", ranges.get(&(1..4)), ranges.get(&(2..4)));

    let value = Span { range: 4..9 };
    let copy = value.clone();
    println!(
        "derived = {:?} {} {:?}",
        value,
        value == copy,
        Span::default()
    );
    println!(
        "all debug = {:?} {:?} {:?} {:?} {:?} {:?}",
        1..2,
        1..=2,
        1..,
        ..2,
        ..=2,
        ..
    );
    println!("pretty = {:#?} width = {:>12?}", "b".."k", "b".."k");
}

fn element_kinds() {
    println!(
        "big = {:?} {:?}",
        (2_u64..5).collect::<Vec<_>>(),
        (-2_i128..=1).rev().collect::<Vec<_>>()
    );
    println!(
        "chars = {:?}",
        ('\u{d7fe}'..='\u{e001}').collect::<Vec<_>>()
    );
    println!("char rev = {:?}", ('a'..'e').rev().collect::<Vec<_>>());

    let words = "b".."k";
    let owned = String::from("ant")..String::from("yak");
    println!(
        "words = {} {} {}",
        words.start,
        words.end,
        words.contains(&"c")
    );
    println!(
        "owned = {} {} {}",
        owned.start,
        owned.end,
        owned.contains(&String::from("cat"))
    );
}

fn empties() {
    let high = 4;
    let low = 2;
    println!(
        "empty = {} {} {} {}",
        (3..3).is_empty(),
        (high..low).is_empty(),
        (high..=low).is_empty(),
        (3..=3).is_empty()
    );
    println!(
        "empty values = {:?} {:?}",
        (high..low).collect::<Vec<_>>(),
        (high..=low).collect::<Vec<_>>()
    );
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
    generic_range(String::from("ant")..String::from("cat"));
    generic_inclusive(String::from("dog")..=String::from("fox"));
    generic_from(String::from("gnu")..);
    fields();
    iterators();
    records();
    element_kinds();
    empties();
    written_order();
}

pub fn panic_case_range_from_overflow() {
    let mut range = (u8::MAX - 1)..;
    let _ = range.next();
    let _ = range.next();
}
