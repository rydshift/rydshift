//! Covers: fixtures::std_drop_cells, fixtures::std_drop_choices, fixtures::std_drop_clone_from.
//! What the standard library drops as it chooses or replaces: `cmp::max`, `min`, `Ord::max`,
//! `min`, `clamp` and the `_by` and `_by_key` forms drop each value they do not return, and
//! every one they hold when a comparison, a key or that drop panics; `Cell::set` and the default
//! `clone_from` install the new value before the old one drops, even as its drop unwinds; the
//! closures `replace_with` and `RefMut::map` own drop as the call ends.

use std::cell::{Cell, RefCell, RefMut};
use std::cmp::Ordering;

use crate::kit::{Brittle, owning};

#[derive(Debug)]
struct Ranked {
    held: Brittle,
    rank: u8,
}

fn quiet(name: &'static str, rank: u8) -> Ranked {
    Ranked {
        held: Brittle::quiet(name),
        rank,
    }
}

fn panicking(name: &'static str, rank: u8) -> Ranked {
    Ranked {
        held: Brittle::panicking(name),
        rank,
    }
}

impl PartialEq for Ranked {
    fn eq(&self, other: &Self) -> bool {
        self.rank == other.rank
    }
}

impl Eq for Ranked {}

impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("compare {} with {}", self.held.name, other.held.name);
        if self.rank == 99 || other.rank == 99 {
            panic!(
                "comparing {} with {} panics",
                self.held.name, other.held.name
            );
        }
        self.rank.cmp(&other.rank)
    }
}

#[derive(Clone)]
struct Holder(Brittle);

fn choices() {
    println!(
        "max gave {}",
        std::cmp::max(quiet("max low", 1), quiet("max high", 2))
            .held
            .name
    );
    println!(
        "max of equals gave {}",
        std::cmp::max(quiet("max first", 1), quiet("max second", 1))
            .held
            .name
    );
    println!(
        "min gave {}",
        std::cmp::min(quiet("min low", 1), quiet("min high", 2))
            .held
            .name
    );
    println!(
        "min of equals gave {}",
        std::cmp::min(quiet("min first", 1), quiet("min second", 1))
            .held
            .name
    );
    println!(
        "method max gave {}",
        quiet("method max low", 1)
            .max(quiet("method max high", 2))
            .held
            .name
    );
    println!(
        "method min gave {}",
        quiet("method min high", 2)
            .min(quiet("method min low", 1))
            .held
            .name
    );
    let clamped = [
        quiet("clamp inside", 2).clamp(quiet("clamp low bound", 1), quiet("clamp high bound", 3)),
        quiet("clamp under", 0).clamp(
            quiet("clamp raising bound", 1),
            quiet("clamp unused high", 3),
        ),
        quiet("clamp over", 5).clamp(
            quiet("clamp unused low", 1),
            quiet("clamp lowering bound", 3),
        ),
    ];
    println!(
        "clamps gave {:?}",
        clamped
            .iter()
            .map(|value| value.held.name)
            .collect::<Vec<_>>()
    );
    let by = std::cmp::max_by(
        quiet("max_by low", 1),
        quiet("max_by high", 2),
        owning!("max_by", |left, right| left.rank.cmp(&right.rank)),
    );
    println!("max_by gave {}", by.held.name);
    let by = std::cmp::min_by(
        quiet("min_by low", 1),
        quiet("min_by high", 2),
        owning!("min_by", |left, right| left.rank.cmp(&right.rank)),
    );
    println!("min_by gave {}", by.held.name);
    let keyed = std::cmp::max_by_key(
        quiet("max_by_key low", 1),
        quiet("max_by_key high", 2),
        owning!("max_by_key", |value| value.rank),
    );
    println!("max_by_key gave {}", keyed.held.name);
    let keyed = std::cmp::min_by_key(
        quiet("min_by_key low", 1),
        quiet("min_by_key high", 2),
        owning!("min_by_key", |value| value.rank),
    );
    println!("min_by_key gave {}", keyed.held.name);
    let keyed = std::cmp::max_by_key(
        quiet("keyed by value low", 1),
        quiet("keyed by value high", 2),
        |value| {
            quiet(
                if value.rank == 1 {
                    "key one"
                } else {
                    "key two"
                },
                value.rank,
            )
        },
    );
    println!("max_by_key by value gave {}", keyed.held.name);
}

fn replacements() {
    let value = Cell::new(Brittle::quiet("old"));
    value.set(Brittle::quiet("new"));
    println!("set done");
    let value = RefCell::new(3_u8);
    let previous =
        value.replace_with(owning!("replace_with closure", |held| held.saturating_add(1)));
    println!("replaced {previous} with {}", value.borrow());
    let value = RefCell::new((5_u8, 6_u8));
    let mapped = RefMut::map(
        value.borrow_mut(),
        owning!("ref mut map closure", |held| &mut held.1),
    );
    println!("mapped {mapped}");
    drop(mapped);
    let source = Holder(Brittle::quiet("source"));
    let mut target = Holder(Brittle::quiet("target old"));
    target.clone_from(&source);
    println!("clone_from done {}", target.0.name);
}

pub fn main() {
    choices();
    replacements();
}

pub fn panic_case_max_unreturned_drop() {
    let _larger = std::cmp::max(
        panicking("max low panics", 1),
        quiet("max high returned", 2),
    );
}

pub fn panic_case_min_unreturned_drop() {
    let _smaller = std::cmp::min(
        quiet("min low returned", 1),
        panicking("min high panics", 2),
    );
}

pub fn panic_case_max_comparison() {
    let _larger = std::cmp::max(quiet("max left", 1), quiet("max right", 99));
}

pub fn panic_case_method_min_comparison() {
    let _smaller = quiet("method min left", 99).min(quiet("method min right", 1));
}

pub fn panic_case_clamp_bounds_out_of_order() {
    let _kept =
        quiet("clamp value", 2).clamp(quiet("clamp high first", 3), quiet("clamp low second", 1));
}

pub fn panic_case_clamp_unreturned_drop() {
    let _kept = quiet("clamp value kept", 2).clamp(
        panicking("clamp low panics", 1),
        quiet("clamp high dropped", 3),
    );
}

pub fn panic_case_clamp_comparison() {
    let _kept =
        quiet("clamp compared", 99).clamp(quiet("clamp low held", 1), quiet("clamp high held", 3));
}

pub fn panic_case_max_by_closure() {
    let _larger = std::cmp::max_by(
        quiet("max_by left", 1),
        quiet("max_by right", 2),
        owning!("max_by panicking", |_left, _right| panic!(
            "max_by compare panics"
        )),
    );
}

pub fn panic_case_min_by_key_key() {
    let _smaller = std::cmp::min_by_key(
        quiet("min_by_key left", 1),
        quiet("min_by_key right", 2),
        owning!("min_by_key panicking", |value: &Ranked| -> u8 {
            if value.rank == 2 {
                panic!("min_by_key key panics");
            }
            value.rank
        }),
    );
}

pub fn panic_case_max_by_unreturned_drop() {
    let _larger = std::cmp::max_by(
        panicking("max_by low panics", 1),
        quiet("max_by high returned", 2),
        owning!("max_by dropping", |left, right| left.rank.cmp(&right.rank)),
    );
}

pub fn panic_case_cell_set_as_old_unwinds() {
    let value = Cell::new(Brittle::panicking("old panic"));
    value.set(Brittle::quiet("new unwind"));
}

pub fn panic_case_replace_with_closure() {
    let value = RefCell::new(7_u8);
    let _previous = value.replace_with(owning!("replace_with panic closure", |_held| panic!(
        "replace_with closure panics"
    )));
}

pub fn panic_case_ref_mut_map_closure() {
    let value = RefCell::new((8_u8, 9_u8));
    let _mapped: RefMut<'_, u8> = RefMut::map(
        value.borrow_mut(),
        owning!("ref mut map panic closure", |_held| panic!(
            "ref mut map closure panics"
        )),
    );
}

pub fn panic_case_clone_from_as_old_unwinds() {
    let source = Holder(Brittle::quiet("source unwind"));
    let mut target = Holder(Brittle::panicking("old panic"));
    target.clone_from(&source);
}
