//! Covers: fixtures_islands::island_value_callables.
//! Island functions generic over an iterator of the program's that hand it what the island owns:
//! a closure of the island's to `for_each`, which the program's impl leaves to Rust's default and
//! so calls through the island's `FnMut`, and pairs unzipped into the island's collections, which
//! Rust's default extends one item at a time; and a closure of the island's handed to `for_each` of
//! the iterator an iterable of the program's makes.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: `pointer` was made from `value`, which is alive.
        let _read = unsafe { pointer.read() };
    };
}

/// Counts down, writing only `next`.
pub struct Countdown(pub u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0)
    }
}

/// Pairs each count with its double, writing only `next`.
pub struct Doubled(pub u8);

impl Iterator for Doubled {
    type Item = (u8, u8);

    fn next(&mut self) -> Option<(u8, u8)> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some((self.0, self.0 * 2))
    }
}

/// Sums what the program's iterator gives, through a closure the island owns.
fn summed<I: Iterator<Item = u32>>(items: I) -> u32 {
    set_aside!();
    let mut total = 0;
    items.for_each(|value| total += value * 10);
    total
}

/// Splits the program's pairs into the island's vectors.
fn split<I: Iterator<Item = (u8, u8)>>(items: I) -> (Vec<u8>, Vec<u8>) {
    set_aside!();
    items.unzip()
}

/// Counts kept by the program, which makes their iterator.
pub struct Bag(pub Vec<u32>);

impl IntoIterator for Bag {
    type Item = u32;
    type IntoIter = std::vec::IntoIter<u32>;

    fn into_iter(self) -> std::vec::IntoIter<u32> {
        self.0.into_iter()
    }
}

/// Sums what the program's iterable gives, through a closure the island owns.
fn listed<C: IntoIterator<Item = u32>>(items: C) -> u32 {
    set_aside!();
    let mut total = 0;
    items.into_iter().for_each(|value| total += value);
    total
}

pub fn main() {
    println!("{}", summed(Countdown(4)));
    println!("{:?}", split(Doubled(3)));
    println!("{}", listed(Bag(vec![4, 5, 6])));
}
