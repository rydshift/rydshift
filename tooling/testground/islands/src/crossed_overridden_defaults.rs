//! Covers: fixtures_islands::island_overridden_defaults.
//! An iterator of the program's that overrides `Iterator::max`, over values whose order reads
//! through a raw pointer, so only an island orders them: walked in the island, which calls the
//! program's override as Rust does, and in the program, whose override orders the values through
//! the island.

use std::cmp::Ordering;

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

/// Counts down, placing each number at its remainder by five of seven times it.
struct Counting {
    from: u32,
}

impl Iterator for Counting {
    type Item = Placed<u32>;

    fn next(&mut self) -> Option<Placed<u32>> {
        self.from = self.from.checked_sub(1)?;
        Some(Placed {
            place: self.from.wrapping_mul(7) % 5,
        })
    }

    fn max(self) -> Option<Placed<u32>> {
        println!("the program's max");
        self.fold(None, |best: Option<Placed<u32>>, next| match best {
            Some(best) if best >= next => Some(best),
            Some(_) | None => Some(next),
        })
    }
}

/// The largest of `values`, walked in the island, or where it starts counting from.
fn largest<Values: IntoIterator<Item = Placed<u32>>>(values: Values) -> u32 {
    let start = 100_u32;
    let pointer = &raw const start;
    // SAFETY: `pointer` points at `start`, which outlives the read.
    let start = unsafe { pointer.read() };
    values
        .into_iter()
        .max()
        .map_or(start, |placed| placed.place)
}

pub fn main() {
    println!("{}", largest(Counting { from: 6 }));
    println!("{}", largest(Counting { from: 0 }));
    println!(
        "{:?}",
        Counting { from: 4 }.max().map(|placed| placed.place)
    );
}
