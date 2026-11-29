//! Rust's sorts compare in an order of their own, which a comparison with side effects shows:
//! by `PartialOrd::lt`, through small sorts and partitions chosen by the type's layout. An
//! unstable sort leaves equal elements where its algorithm puts them, and a comparison that
//! panics leaves the slice as the sort's guards do.

use std::cell::Cell;
use std::cmp::Ordering;

/// Ordered by its value, saying so whenever it is compared, by whichever method.
#[derive(Debug, PartialEq, Eq)]
struct Loud(u32);

impl PartialOrd for Loud {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    fn lt(&self, other: &Self) -> bool {
        println!("lt {} {}", self.0, other.0);
        self.0 < other.0
    }

    fn le(&self, other: &Self) -> bool {
        println!("le {} {}", self.0, other.0);
        self.0 <= other.0
    }
}

impl Ord for Loud {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

/// A key with a destructor.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Key(u32);

impl Drop for Key {
    fn drop(&mut self) {
        println!("drop key {}", self.0);
    }
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// A type with no size, whose comparisons a sort never makes.
#[derive(PartialEq, Eq)]
struct Nothing;

impl PartialOrd for Nothing {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Nothing {
    fn cmp(&self, _other: &Self) -> Ordering {
        println!("compared nothing");
        Ordering::Equal
    }
}

fn scrambled(count: u32) -> Vec<u32> {
    (0..count)
        .map(|index| index.wrapping_mul(2_654_435_761) % 97)
        .collect()
}

fn pairs() -> Vec<(u32, char)> {
    (0..40)
        .map(|index| {
            (
                index % 3,
                char::from(b'a' + u8::try_from(index % 26).unwrap_or(0)),
            )
        })
        .collect()
}

pub fn main() {
    let mut louds: Vec<Loud> = scrambled(6).into_iter().map(Loud).collect();
    louds.sort();
    println!("{louds:?}");

    let mut louds: Vec<Loud> = scrambled(24).into_iter().map(Loud).collect();
    louds.sort_unstable();
    println!("{louds:?}");

    let mut by_key = pairs();
    by_key.sort_unstable_by_key(|pair| pair.0);
    println!("{by_key:?}");
    let mut by = pairs();
    by.sort_unstable_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
    println!("{by:?}");
    let mut stable = pairs();
    stable.sort_by_key(|pair| pair.0);
    println!("{stable:?}");

    let mut calls = 0;
    let mut counted = scrambled(300);
    counted.sort_by(|left, right| {
        calls += 1;
        left.cmp(right)
    });
    println!("stable {calls} comparisons, {:?}", &counted[..10]);
    calls = 0;
    let mut counted = scrambled(300);
    counted.sort_unstable_by(|left, right| {
        calls += 1;
        left.cmp(right)
    });
    println!("unstable {calls} comparisons, {:?}", &counted[..10]);
    let mut wide: Vec<[u64; 13]> = scrambled(50)
        .into_iter()
        .map(|value| [u64::from(value); 13])
        .collect();
    calls = 0;
    wide.sort_unstable_by(|left, right| {
        calls += 1;
        left[0].cmp(&right[0])
    });
    println!("wide {calls} comparisons");

    let mut cells: Vec<Cell<u32>> = Vec::new();
    for value in scrambled(30) {
        cells.push(Cell::new(value));
    }
    calls = 0;
    cells.sort_by(|left, right| {
        calls += 1;
        left.get().cmp(&right.get())
    });
    println!("cells {calls} comparisons, first {}", cells[0].get());

    let mut nothing = [Nothing, Nothing, Nothing];
    nothing.sort();
    nothing.sort_unstable();
    println!("sorted nothing");

    let mut keyed: Vec<u32> = vec![3, 1, 2];
    keyed.sort_by_key(|value| Key(*value));
    println!("{keyed:?}");
    let mut cached: Vec<u32> = vec![3, 1, 2, 1];
    cached.sort_by_cached_key(|value| Key(*value));
    println!("{cached:?}");

    let mut selected = scrambled(30);
    let (before, nth, after) = selected.select_nth_unstable(12);
    println!("{} {nth} {}", before.len(), after.len());
    let mut selected = pairs();
    let (_, nth, _) = selected.select_nth_unstable_by_key(20, |pair| pair.0);
    println!("{nth:?}");
    *nth = (9, 'z');
    println!("{:?}", &selected[18..23]);
    let mut louds: Vec<Loud> = (0..4).map(Loud).collect();
    louds.select_nth_unstable_by(1, |left, right| right.0.cmp(&left.0));
    println!("{louds:?}");

    let louds: Vec<Loud> = (0..40)
        .map(|index| Loud(if index == 3 { 0 } else { index }))
        .collect();
    println!("{}", louds.is_sorted());
    println!("{}", louds.iter().is_sorted());
    println!("{}", [1, 2, 2, 5].is_sorted_by(|left, right| left < right));
    println!(
        "{}",
        [4, 2, 1].iter().is_sorted_by(|left, right| left >= right)
    );
    println!("{}", ["a", "bb", "ccc"].is_sorted_by_key(|text| text.len()));
    println!(
        "{}",
        [3_u32, 1, 2].iter().is_sorted_by_key(|value| Key(*value))
    );
}

/// The comparison panics partway: the slice holds every element, where the sort's guards put
/// them, and the elements drop in that order.
pub fn panic_case_comparison_panics() {
    let mut values: Vec<Noisy> = scrambled(40).into_iter().map(Noisy).collect();
    let mut calls = 0;
    values.sort_by(|left, right| {
        calls += 1;
        if calls == 70 {
            panic!("comparison {calls}");
        }
        left.0.cmp(&right.0)
    });
}

pub fn panic_case_unstable_comparison_panics() {
    let mut values: Vec<Noisy> = scrambled(40).into_iter().map(Noisy).collect();
    let mut calls = 0;
    values.sort_unstable_by(|left, right| {
        calls += 1;
        if calls == 90 {
            panic!("comparison {calls}");
        }
        left.0.cmp(&right.0)
    });
}

/// A comparison that is no order at all: the merge finds the halves do not fit together.
pub fn panic_case_no_total_order() {
    let mut values: Vec<u32> = scrambled(40);
    let mut flip = false;
    values.sort_by(|_, _| {
        flip = !flip;
        if flip {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    });
    println!("{values:?}");
}

pub fn panic_case_select_past_the_end() {
    let mut values = [1, 2, 3];
    values.select_nth_unstable(5);
}

/// The key function panics while keys are cached: those made so far drop in order.
pub fn panic_case_cached_key_panics() {
    let mut values: Vec<u32> = vec![4, 2, 9, 1];
    values.sort_by_cached_key(|value| {
        if *value == 9 {
            panic!("no key for 9");
        }
        Key(*value)
    });
}
