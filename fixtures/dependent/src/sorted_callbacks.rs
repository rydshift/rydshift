//! A dependency's generic code that sorts values holding trait objects, handed the layout of
//! what it sorts by this crate: at a key type this crate names, and at keys its own generic code
//! passes through, few enough for an insertion sort and enough for a merge.

use std::fmt::Debug;

use fixtures_dependency_base::by_key;

/// Pairs of each of `keys` and a callback that returns ten times its position.
fn callbacks<T: Clone>(keys: &[T]) -> Vec<(T, Box<dyn Fn() -> u8>)> {
    keys.iter()
        .zip(0u8..)
        .map(|(key, position)| {
            let callback: Box<dyn Fn() -> u8> = Box::new(move || position.wrapping_mul(10));
            (key.clone(), callback)
        })
        .collect()
}

/// Sorts `keys` with their callbacks through the dependency and prints each key with what its
/// callback returns.
fn called<T: Ord + Clone + Debug>(keys: &[T]) {
    let shown: Vec<(T, u8)> = by_key(callbacks(keys))
        .into_iter()
        .map(|(key, callback)| (key, callback()))
        .collect();
    println!("{shown:?}");
}

pub fn main() {
    let first: Box<dyn Fn() -> u8> = Box::new(|| 1);
    let second: Box<dyn Fn() -> u8> = Box::new(|| 2);
    let sorted = by_key(vec![(2, first), (1, second)]);
    let shown: Vec<(i32, u8)> = sorted
        .iter()
        .map(|(key, callback)| (*key, callback()))
        .collect();
    println!("{shown:?}");
    called(&[3u8, 1, 2, 1, 3]);
    called(&["pear", "fig", "pear", "apple"].map(String::from));
    called(&[(2u64, 'b'), (1, 'z'), (2, 'a')]);
    let many: Vec<u32> = (0..40u32).map(|value| value.wrapping_mul(7) % 5).collect();
    called(&many);
}
