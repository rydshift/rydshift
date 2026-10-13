//! Copies of a tuple, an array and an option whose leaves are `Copy` only through a supertrait,
//! and equality reached through `Eq`.

use std::fmt::Debug;

trait Cell: Copy + Debug {
    fn bump(self) -> Self;
}

trait Key: Eq + Debug {
    fn code(&self) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Count(i32);

impl Cell for Count {
    fn bump(self) -> Self {
        Count(self.0 + 1)
    }
}

impl Key for Count {
    fn code(&self) -> i32 {
        self.0
    }
}

fn pair_twice<T: Cell>(pair: &(T, T)) -> ((T, T), (T, T)) {
    let mut changed = *pair;
    changed.0 = changed.0.bump();
    (*pair, changed)
}

fn row_twice<T: Cell>(row: &[T; 3]) -> ([T; 3], [T; 3]) {
    let mut changed = *row;
    changed[1] = changed[1].bump();
    (*row, changed)
}

fn maybe_twice<T: Cell>(held: &Option<(T, i32)>) -> [Option<(T, i32)>; 2] {
    let mut changed = *held;
    if let Some((cell, count)) = &mut changed {
        *cell = cell.bump();
        *count += 1;
    }
    [*held, changed]
}

fn same_key<K: Key>(left: &K, right: &K) -> bool {
    left == right
}

fn keys_match<K: Key>(left: &(K, K), right: &(K, K)) -> bool {
    left == right && left.0.code() == right.0.code()
}

pub fn main() {
    println!("{:?}", pair_twice(&(Count(1), Count(2))));
    println!("{:?}", row_twice(&[Count(1), Count(2), Count(3)]));
    println!("{:?}", maybe_twice(&Some((Count(4), 0))));
    println!("{:?}", maybe_twice::<Count>(&None));
    println!(
        "{} {}",
        same_key(&Count(1), &Count(1)),
        same_key(&Count(1), &Count(2))
    );
    println!(
        "{} {}",
        keys_match(&(Count(1), Count(2)), &(Count(1), Count(2))),
        keys_match(&(Count(1), Count(2)), &(Count(1), Count(3)))
    );
}
