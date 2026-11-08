//! Values iterated through `IntoIterator`: a collection of the program's, which is no iterator
//! but gives one, handed to an adapter and to generic code, and the standard library's
//! collections and iterators handed to generic code that takes `impl IntoIterator`.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// Says when it is dropped.
struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop loud {}", self.0);
    }
}

/// A collection of the program's.
struct Shelf {
    books: Vec<u32>,
}

/// What a shelf gives, book by book from the back, and says when it is dropped.
struct Books {
    books: Vec<u32>,
}

impl Iterator for Books {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.books.pop()
    }
}

impl Drop for Books {
    fn drop(&mut self) {
        println!("drop books with {} left", self.books.len());
    }
}

impl IntoIterator for Shelf {
    type Item = u32;
    type IntoIter = Books;
    fn into_iter(self) -> Books {
        Books { books: self.books }
    }
}

/// Counts down from `left`.
struct Countdown {
    left: u32,
}

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.left = self.left.checked_sub(1)?;
        Some(self.left)
    }
}

fn looped<J: IntoIterator<Item = u32>>(values: J) -> u32 {
    let mut total = 0;
    for value in values {
        total += value * 10;
    }
    total
}

fn gathered<J: IntoIterator<Item = u32>>(values: J) -> Vec<u32> {
    values.into_iter().map(|value| value + 1).collect()
}

fn appended<J: IntoIterator<Item = u32>>(values: J) -> Vec<u32> {
    [0].into_iter().chain(values).collect()
}

fn first_of<J: IntoIterator>(values: J) -> Option<J::Item> {
    values.into_iter().next()
}

fn next_projected<J: IntoIterator>(iterator: &mut J::IntoIter) -> Option<J::Item> {
    iterator.next()
}

fn louds<J: IntoIterator<Item = Loud>>(values: J) -> u32 {
    let mut iterator = values.into_iter();
    let first = iterator.next().map_or(0, |loud| loud.0);
    println!("took {first}");
    first
}

/// Collections extended with, and built from, values of the program's.
fn extended() {
    let mut values = vec![0];
    values.extend(Shelf { books: vec![1, 2] });
    values.extend(Countdown { left: 2 });
    println!("{values:?}");
    let mut set = BTreeSet::new();
    set.extend(Shelf { books: vec![5, 3] });
    println!("{set:?}");
    let mut deque = VecDeque::new();
    deque.extend(Countdown { left: 2 });
    println!("{deque:?}");
    let collected = Vec::from_iter(Shelf { books: vec![7, 8] });
    println!("{collected:?}");
    let map: HashMap<u32, u32> =
        HashMap::from_iter(Countdown { left: 2 }.map(|value| (value, value)));
    println!("{}", map.len());
}

pub fn main() {
    extended();
    println!("{}", looped(Shelf { books: vec![1, 2] }));
    println!("{}", looped(vec![3, 4]));
    println!("{}", looped([5, 6]));
    println!("{}", looped(Some(7)));
    println!("{}", looped(Countdown { left: 3 }));
    println!("{}", looped(1..4));
    println!(
        "{:?}",
        gathered(Shelf {
            books: vec![1, 2, 3]
        })
    );
    println!("{:?}", gathered(vec![4, 5]));
    println!("{:?}", gathered(Countdown { left: 2 }));
    let map: BTreeMap<u32, u32> = [(1, 10), (2, 20)].into_iter().collect();
    println!("{:?}", gathered(map.values().copied()));
    println!("{:?}", appended(Shelf { books: vec![7, 8] }));
    println!("{:?}", appended(None));
    println!("{:?}", first_of(Shelf { books: vec![9] }));
    println!("{:?}", first_of(vec!["a", "b"]));
    let mut projected = Shelf { books: vec![10] }.into_iter();
    println!("{:?}", next_projected::<Shelf>(&mut projected));
    println!(
        "{:?}",
        (0..2).chain(Shelf { books: vec![5] }).collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        (0..9).zip(Shelf { books: vec![5, 6] }).collect::<Vec<_>>()
    );
    let shelves: Vec<u32> = (1..3)
        .flat_map(|count| Shelf {
            books: (0..count).collect(),
        })
        .collect();
    println!("{shelves:?}");
    let nested: Vec<u32> = vec![Shelf { books: vec![1] }, Shelf { books: vec![2, 3] }]
        .into_iter()
        .flatten()
        .collect();
    println!("{nested:?}");
    let mut partly = (1..3).chain(Shelf {
        books: vec![4, 5, 6],
    });
    println!("{:?}", partly.nth(3));
    drop(partly);
    println!("{}", louds(vec![Loud(1), Loud(2), Loud(3)]));
    println!("{}", louds([Loud(4), Loud(5), Loud(6)]));
    println!("{:?}", Shelf { books: vec![1, 2] }.into_iter().eq([2, 1]));
}

/// Gives one value, then panics, and says when it is dropped.
struct Failing {
    given: bool,
}

impl Iterator for Failing {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        assert!(!self.given, "no second value");
        self.given = true;
        Some(1)
    }
}

impl Drop for Failing {
    fn drop(&mut self) {
        println!("drop failing");
    }
}

/// The iterator an `extend` is handed is dropped as the panic of its `next` unwinds.
pub fn panic_case_extend_panics() {
    let mut values = vec![0];
    values.extend(Failing { given: false });
}
