//! Covers: fixtures::into_iterator_values, fixtures::into_iterator_kinds.
//! Values iterated through `IntoIterator`: a collection of the program's that is no iterator but
//! gives one, handed to adapters, `extend`, `from_iter` and generic code; the standard
//! collections, mutable and shared borrows of them, results and boxed slices through a bound;
//! and the iterator an `extend` is handed, dropped as its `next` panics.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use crate::kit::Tick;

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

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

fn shelf(books: &[u32]) -> Shelf {
    Shelf {
        books: books.to_vec(),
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

fn first_tick<J: IntoIterator<Item = Tick>>(values: J) -> u8 {
    let mut iterator = values.into_iter();
    iterator.next().map_or(0, |tick| tick.0)
}

fn add_mut<'value, Iterable: IntoIterator<Item = &'value mut i32>>(values: Iterable) {
    for value in values {
        *value += 10;
    }
}

fn sum_shared<'value, Iterable: IntoIterator<Item = &'value i32>>(values: Iterable) -> i32 {
    values.into_iter().copied().sum()
}

fn sum_owned<Iterable: IntoIterator<Item = i32>>(values: Iterable) -> i32 {
    values.into_iter().sum()
}

fn programs_own() {
    let mut values = vec![0];
    values.extend(shelf(&[1, 2]));
    values.extend(Countdown(2));
    let mut set = BTreeSet::new();
    set.extend(shelf(&[5, 3]));
    let mut deque = VecDeque::new();
    deque.extend(Countdown(2));
    let collected = Vec::from_iter(shelf(&[7, 8]));
    let map: HashMap<u32, u32> = HashMap::from_iter(Countdown(2).map(|value| (value, value)));
    println!("{values:?} {set:?} {deque:?} {collected:?} {}", map.len());
    println!(
        "{} {} {} {} {} {}",
        looped(shelf(&[1, 2])),
        looped(vec![3, 4]),
        looped([5, 6]),
        looped(Some(7)),
        looped(Countdown(3)),
        looped(1..4)
    );
    let tree: BTreeMap<u32, u32> = [(1, 10), (2, 20)].into_iter().collect();
    println!(
        "{:?} {:?} {:?} {:?}",
        gathered(shelf(&[1, 2, 3])),
        gathered(vec![4, 5]),
        gathered(Countdown(2)),
        gathered(tree.values().copied())
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        appended(shelf(&[7, 8])),
        appended(None),
        first_of(shelf(&[9])),
        first_of(vec!["a", "b"])
    );
    let mut projected = shelf(&[10]).into_iter();
    println!("{:?}", next_projected::<Shelf>(&mut projected));
    println!(
        "{:?} {:?}",
        (0..2).chain(shelf(&[5])).collect::<Vec<_>>(),
        (0..9).zip(shelf(&[5, 6])).collect::<Vec<_>>()
    );
    let shelves: Vec<u32> = (1..3)
        .flat_map(|count| Shelf {
            books: (0..count).collect(),
        })
        .collect();
    let nested: Vec<u32> = vec![shelf(&[1]), shelf(&[2, 3])]
        .into_iter()
        .flatten()
        .collect();
    println!("{shelves:?} {nested:?}");
    let mut partly = (1..3).chain(shelf(&[4, 5, 6]));
    println!("{:?}", partly.nth(3));
    drop(partly);
    println!(
        "{} {}",
        first_tick(vec![Tick(1), Tick(2), Tick(3)]),
        first_tick([Tick(4), Tick(5), Tick(6)])
    );
    println!("{:?}", shelf(&[1, 2]).into_iter().eq([2, 1]));
}

#[expect(clippy::for_kv_map, reason = "`IntoIterator` of mutable maps")]
fn kinds() {
    let mut vector = vec![1, 2];
    add_mut(&mut vector);
    let mut deque = VecDeque::from([3, 4]);
    add_mut(&mut deque);
    for value in &mut deque {
        *value += 1;
    }
    let mut tree = BTreeMap::from([(1, 5), (2, 6)]);
    for (_, value) in &mut tree {
        *value += 10;
    }
    let mut table = HashMap::from([(1, 7), (2, 8)]);
    for (_, value) in &mut table {
        *value += 10;
    }
    println!(
        "{vector:?} {deque:?} {tree:?} {}",
        table.values().sum::<i32>()
    );
    println!(
        "{} {}",
        sum_owned(Ok::<i32, i32>(13)),
        sum_owned(Err::<i32, i32>(99))
    );
    println!(
        "{} {}",
        sum_shared(&Ok::<i32, i32>(14)),
        sum_shared(&Err::<i32, i32>(98))
    );
    let mut ok: Result<i32, i32> = Ok(15);
    add_mut(&mut ok);
    let boxed: Box<[i32]> = vec![16, 17].into_boxed_slice();
    let shared: Box<[i32]> = vec![18, 19].into_boxed_slice();
    println!("{ok:?} {} {}", sum_owned(boxed), sum_shared(&shared));
}

pub fn main() {
    programs_own();
    kinds();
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

pub fn panic_case_extend_next() {
    let mut values = vec![0];
    values.extend(Failing { given: false });
}
