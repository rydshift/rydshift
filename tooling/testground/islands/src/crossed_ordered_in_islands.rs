//! Covers: fixtures_islands::island_ordered_in_islands.
//! Iterators of values whose order only an island knows: a type that crosses, whose `Ord` reads
//! through a raw pointer and is generic over what no proxy stands for, so translated code has no
//! such impl. The methods of `Iterator` that ask for it are called by no translated code, so the
//! program's iterator, lent by a proxy, and the one the island makes of it are without them, and
//! the island orders what it walks by the methods' defaults. The type is a dependency's and this
//! crate's, whose own generic code that orders it runs in the island too.

use std::cell::RefCell;
use std::cmp::Ordering;

use fixtures_islands_handle_dependency::Ranked;

/// A value ordered by an impl only an island runs.
#[derive(Clone, Copy, Debug)]
struct Placed<T> {
    place: T,
}

impl<T: Ord + Copy> Ord for Placed<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        let place = self.place;
        let pointer = &raw const place;
        // SAFETY: `pointer` points at `place`, which outlives the read.
        unsafe { pointer.read() }.cmp(&other.place)
    }
}

impl<T: Ord + Copy> PartialOrd for Placed<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord + Copy> PartialEq for Placed<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: Ord + Copy> Eq for Placed<T> {}

/// Counts down, in the program, over what `made` makes of each number.
struct Counting<Value> {
    from: u32,
    made: fn(u32) -> Value,
}

impl<Value> Iterator for Counting<Value> {
    type Item = Value;

    fn next(&mut self) -> Option<Value> {
        self.from = self.from.checked_sub(1)?;
        Some((self.made)(self.from))
    }
}

/// Walks the program's iterator in the island, where it is ordered too.
fn ranks<Values: IntoIterator<Item = Ranked<u32>>>(values: Values) -> u32 {
    let start = 100_u32;
    let pointer = &raw const start;
    // SAFETY: `pointer` points at `start`, which outlives the read.
    let start = unsafe { pointer.read() };
    let largest = values.into_iter().max().map_or(0, |value| value.rank);
    start + largest
}

fn places<Values: IntoIterator<Item = Placed<u32>>>(values: Values) -> u32 {
    let start = 200_u32;
    let pointer = &raw const start;
    // SAFETY: `pointer` points at `start`, which outlives the read.
    let start = unsafe { pointer.read() };
    let mut total = start;
    for value in values {
        total += value.place;
    }
    total
}

/// Orders them without a program's iterator, in the island.
fn smallest(numbers: &[u32]) -> Option<u32> {
    numbers
        .iter()
        .map(|place| Placed { place: *place })
        .min()
        .map(|value| value.place)
}

/// Takes what crosses to no island and is named by a static, so it stays translated.
fn run(log: &RefCell<Vec<String>>) {
    let mut log = log.borrow_mut();
    let counting = |from| Counting {
        from,
        made: |rank| Ranked { rank },
    };
    log.push(format!("ranks {}", ranks(counting(5))));
    let ranked: fn(Vec<Ranked<u32>>) -> u32 = ranks;
    log.push(format!(
        "ranks {}",
        ranked(vec![Ranked { rank: 3 }, Ranked { rank: 8 }])
    ));
    log.push(format!("ranks {}", ranks(counting(0))));
    let counting = |from| Counting {
        from,
        made: |place| Placed { place },
    };
    log.push(format!("places {}", places(counting(4))));
    log.push(format!(
        "places {}",
        places(counting(3).filter(|value| value.place != 1))
    ));
    log.push(format!(
        "smallest {:?} {:?}",
        smallest(&[4, 2, 9]),
        smallest(&[])
    ));
}

static RUN: fn(&RefCell<Vec<String>>) = run;

pub fn main() {
    let log = RefCell::new(Vec::new());
    RUN(&log);
    for line in log.borrow().iter() {
        println!("{line}");
    }
}
