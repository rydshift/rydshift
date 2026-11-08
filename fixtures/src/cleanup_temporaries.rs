//! Cleanup owned by standard-library calls: closures and iterator state, array-map guards,
//! choice keys, witness-made iterators, and selection closures.

use std::cell::Cell;
use std::hint::black_box;

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Values;

struct DroppingIter(u8);

impl Iterator for DroppingIter {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let value = self.0;
        self.0 = self.0.saturating_sub(1);
        (value != 0).then_some(value)
    }
}

impl Drop for DroppingIter {
    fn drop(&mut self) {
        println!("drop iterator {}", self.0);
    }
}

impl IntoIterator for Values {
    type Item = u8;
    type IntoIter = DroppingIter;

    fn into_iter(self) -> DroppingIter {
        DroppingIter(2)
    }
}

fn library_closures() {
    let capture = Loud("fill closure");
    let mut values = [Loud("old one"), Loud("old two")];
    values.fill_with(move || {
        let _ = &capture;
        Loud("filled")
    });
    drop(values);

    let cell = Cell::new(Loud("cell old"));
    cell.set(Loud("cell new"));
    drop(cell.into_inner());
}

fn iterators() {
    let capture = Loud("adapter closure");
    #[expect(
        clippy::manual_inspect,
        reason = "the fixture needs a map adapter whose hidden closure owns drop glue"
    )]
    let adapted = [1, 2].into_iter().map(move |value| {
        let _ = &capture;
        value
    });
    drop(adapted);

    let capture = Loud("consumer closure");
    let found = DroppingIter(3).any(move |value| {
        let _ = &capture;
        value == 2
    });
    println!("found {found}");

    let state = vec![Loud("state")];
    let scanned = [1].into_iter().scan(state, |state, _| {
        state.push(Loud("state pushed"));
        Some(1)
    });
    drop(scanned);

    let scanned = [2]
        .into_iter()
        .scan(Loud("value state"), |_, value| Some(value));
    drop(scanned);

    let key_capture = Loud("key closure");
    let smallest = [2, 1].into_iter().min_by_key(move |value| {
        let _ = &key_capture;
        Loud(if *value == 1 { "key one" } else { "key two" })
    });
    println!("smallest {smallest:?}");

    let made = Values.into_iter().next();
    println!("made {made:?}");
}

fn arrays_and_choices() {
    let capture = Loud("from fn closure");
    let made: [Loud; 2] = std::array::from_fn(move |_| {
        let _ = &capture;
        Loud("from fn value")
    });
    drop(made);

    let mapped = [Loud("array one"), Loud("array two")].map(|value| Loud(value.0));
    drop(mapped);

    let capture = Loud("choice closure");
    let chosen = std::cmp::min_by_key(Loud("left"), Loud("right"), move |value| {
        let _ = &capture;
        Loud(value.0)
    });
    println!("chosen {}", chosen.0);
    drop(chosen);

    let chosen = std::cmp::max_by(Loud("max by left"), Loud("max by right"), |left, right| {
        left.cmp(right)
    });
    println!("chosen {}", chosen.0);
    drop(chosen);
    let chosen = std::cmp::min_by(Loud("min by left"), Loud("min by right"), |left, right| {
        left.cmp(right)
    });
    println!("chosen {}", chosen.0);
    drop(chosen);
    let chosen = std::cmp::max_by_key(Loud("max key left"), Loud("max key right"), |value| {
        Loud(value.0)
    });
    println!("chosen {}", chosen.0);
    drop(chosen);

    let capture = Loud("inspect closure");
    let inspected = Some(1).inspect(move |_| {
        let _ = &capture;
    });
    println!("inspected {inspected:?}");

    let capture = Loud("selection closure");
    let mut values = [3, 1, 2];
    let (_, selected, _) = values.select_nth_unstable_by_key(1, move |value| {
        let _ = &capture;
        *value
    });
    println!("selected {selected}");
}

pub fn main() {
    library_closures();
    iterators();
    arrays_and_choices();
}

pub fn panic_case_array_map_cleanup() {
    let _ = [Loud("first"), Loud("panic input"), Loud("remaining")].map(|value| {
        if black_box(value.0) == "panic input" {
            panic!("array map");
        }
        Loud("mapped")
    });
}

pub fn panic_case_choice_key_cleanup() {
    let capture = Loud("panicking choice closure");
    let _ = std::cmp::min_by_key(Loud("left"), Loud("right"), move |value| {
        let _ = &capture;
        if black_box(value.0) == "left" {
            panic!("choice key");
        }
        Loud("key")
    });
}

pub fn panic_case_max_by_cleanup() {
    let _ = std::cmp::max_by(Loud("left"), Loud("right"), |_, _| panic!("max comparison"));
}

pub fn panic_case_min_by_cleanup() {
    let _ = std::cmp::min_by(Loud("left"), Loud("right"), |_, _| panic!("min comparison"));
}

pub fn panic_case_max_by_key_cleanup() {
    let _ = std::cmp::max_by_key(Loud("left"), Loud("right"), |value| {
        if black_box(value.0) == "left" {
            panic!("max key");
        }
        Loud("key")
    });
}

pub fn panic_case_iterator_closure_cleanup() {
    let capture = Loud("panicking closure");
    let _ = DroppingIter(2).any(move |value| {
        let _ = &capture;
        if black_box(value) == 1 {
            panic!("iterator closure");
        }
        false
    });
}
