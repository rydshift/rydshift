//! `cmp::max`, `cmp::min`, `Ord::max`, `Ord::min`, `Ord::clamp` and `cmp::max_by`, `min_by`,
//! `max_by_key` and `min_by_key` drop each value they do not return, and every one they hold when
//! a comparison, a key or that drop panics. A closure that owns a value is dropped as the call
//! ends.

use std::cmp::Ordering;

#[derive(Debug)]
struct Noisy {
    name: &'static str,
    rank: u8,
    panic: bool,
}

impl Noisy {
    fn quiet(name: &'static str, rank: u8) -> Self {
        Self {
            name,
            rank,
            panic: false,
        }
    }

    fn panicking(name: &'static str, rank: u8) -> Self {
        Self {
            name,
            rank,
            panic: true,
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
        self.rank == other.rank
    }
}

impl Eq for Noisy {}

impl PartialOrd for Noisy {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Noisy {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("compare {} with {}", self.name, other.name);
        if self.rank == 99 || other.rank == 99 {
            panic!("comparing {} with {} panics", self.name, other.name);
        }
        self.rank.cmp(&other.rank)
    }
}

/// A value the closures own, which says when they are dropped.
struct Held(&'static str);

impl Drop for Held {
    fn drop(&mut self) {
        println!("drop held {}", self.0);
    }
}

fn plain() {
    let larger = std::cmp::max(Noisy::quiet("max low", 1), Noisy::quiet("max high", 2));
    println!("max gave {}", larger.name);
    let equal = std::cmp::max(Noisy::quiet("max first", 1), Noisy::quiet("max second", 1));
    println!("max of equals gave {}", equal.name);
    let smaller = std::cmp::min(Noisy::quiet("min low", 1), Noisy::quiet("min high", 2));
    println!("min gave {}", smaller.name);
    let equal = std::cmp::min(Noisy::quiet("min first", 1), Noisy::quiet("min second", 1));
    println!("min of equals gave {}", equal.name);
    let larger = Noisy::quiet("method max low", 1).max(Noisy::quiet("method max high", 2));
    println!("method max gave {}", larger.name);
    let smaller = Noisy::quiet("method min high", 2).min(Noisy::quiet("method min low", 1));
    println!("method min gave {}", smaller.name);
    let kept = Noisy::quiet("clamp inside", 2).clamp(
        Noisy::quiet("clamp low bound", 1),
        Noisy::quiet("clamp high bound", 3),
    );
    println!("clamp gave {}", kept.name);
    let raised = Noisy::quiet("clamp under", 0).clamp(
        Noisy::quiet("clamp raising bound", 1),
        Noisy::quiet("clamp unused high", 3),
    );
    println!("clamp gave {}", raised.name);
    let lowered = Noisy::quiet("clamp over", 5).clamp(
        Noisy::quiet("clamp unused low", 1),
        Noisy::quiet("clamp lowering bound", 3),
    );
    println!("clamp gave {}", lowered.name);
}

fn by_closures() {
    let held = Held("max_by");
    let larger = std::cmp::max_by(
        Noisy::quiet("max_by low", 1),
        Noisy::quiet("max_by high", 2),
        move |left, right| {
            let _ = &held;
            left.rank.cmp(&right.rank)
        },
    );
    println!("max_by gave {}", larger.name);
    let held = Held("min_by");
    let smaller = std::cmp::min_by(
        Noisy::quiet("min_by low", 1),
        Noisy::quiet("min_by high", 2),
        move |left, right| {
            let _ = &held;
            left.rank.cmp(&right.rank)
        },
    );
    println!("min_by gave {}", smaller.name);
    let held = Held("max_by_key");
    let larger = std::cmp::max_by_key(
        Noisy::quiet("max_by_key low", 1),
        Noisy::quiet("max_by_key high", 2),
        move |value| {
            let _ = &held;
            value.rank
        },
    );
    println!("max_by_key gave {}", larger.name);
    let held = Held("min_by_key");
    let smaller = std::cmp::min_by_key(
        Noisy::quiet("min_by_key low", 1),
        Noisy::quiet("min_by_key high", 2),
        move |value| {
            let _ = &held;
            value.rank
        },
    );
    println!("min_by_key gave {}", smaller.name);
    let larger = std::cmp::max_by_key(
        Noisy::quiet("keyed by value low", 1),
        Noisy::quiet("keyed by value high", 2),
        |value| {
            Noisy::quiet(
                if value.rank == 1 {
                    "key one"
                } else {
                    "key two"
                },
                value.rank,
            )
        },
    );
    println!("max_by_key by value gave {}", larger.name);
}

pub fn main() {
    plain();
    by_closures();
}

pub fn panic_case_max_unreturned_drop_panics() {
    let _larger = std::cmp::max(
        Noisy::panicking("max low panics", 1),
        Noisy::quiet("max high returned", 2),
    );
}

pub fn panic_case_min_unreturned_drop_panics() {
    let _smaller = std::cmp::min(
        Noisy::quiet("min low returned", 1),
        Noisy::panicking("min high panics", 2),
    );
}

pub fn panic_case_max_comparison_panics() {
    let _larger = std::cmp::max(Noisy::quiet("max left", 1), Noisy::quiet("max right", 99));
}

pub fn panic_case_method_min_comparison_panics() {
    let _smaller = Noisy::quiet("method min left", 99).min(Noisy::quiet("method min right", 1));
}

pub fn panic_case_clamp_bounds_out_of_order() {
    let _kept = Noisy::quiet("clamp value", 2).clamp(
        Noisy::quiet("clamp high first", 3),
        Noisy::quiet("clamp low second", 1),
    );
}

pub fn panic_case_clamp_unreturned_drop_panics() {
    let _kept = Noisy::quiet("clamp value kept", 2).clamp(
        Noisy::panicking("clamp low panics", 1),
        Noisy::quiet("clamp high dropped", 3),
    );
}

pub fn panic_case_clamp_comparison_panics() {
    let _kept = Noisy::quiet("clamp compared", 99).clamp(
        Noisy::quiet("clamp low held", 1),
        Noisy::quiet("clamp high held", 3),
    );
}

pub fn panic_case_max_by_closure_panics() {
    let held = Held("max_by panicking");
    let _larger = std::cmp::max_by(
        Noisy::quiet("max_by left", 1),
        Noisy::quiet("max_by right", 2),
        move |_, _| {
            let _ = &held;
            panic!("max_by compare panics")
        },
    );
}

pub fn panic_case_min_by_key_key_panics() {
    let held = Held("min_by_key panicking");
    let _smaller = std::cmp::min_by_key(
        Noisy::quiet("min_by_key left", 1),
        Noisy::quiet("min_by_key right", 2),
        move |value: &Noisy| -> u8 {
            let _ = &held;
            if value.rank == 2 {
                panic!("min_by_key key panics");
            }
            value.rank
        },
    );
}

pub fn panic_case_max_by_unreturned_drop_panics() {
    let held = Held("max_by dropping");
    let _larger = std::cmp::max_by(
        Noisy::panicking("max_by low panics", 1),
        Noisy::quiet("max_by high returned", 2),
        move |left, right| {
            let _ = &held;
            left.rank.cmp(&right.rank)
        },
    );
}
