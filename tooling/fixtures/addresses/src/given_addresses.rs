//! The addresses of references the standard library gives to values held by value: an element of
//! a vector or a slice by `first`, `get`, `last`, `iter`, indexing and their `_mut` kin, and of an
//! array by `first`; a value of a hash map by `get`, `values` and `iter`; a value of a tree map by
//! `get`, `first_key_value` and `iter`; an element of a set and of a deque, which wraps around its
//! buffer once pushed at the front. Each lies where the element does, the next past it by the size
//! of an element or of an entry, and an iterator's adapters, a closure fed its items and a
//! function of the crate give the same, of integers as of records, and so does a slice iterated
//! in a closure another call is handed. `as_ptr` points where the first element lies.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt;
use std::ptr;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
struct Cell {
    weight: u32,
    mark: u16,
}

impl fmt::Display for Cell {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.weight, self.mark)
    }
}

fn address(cell: &Cell) -> usize {
    ptr::from_ref(cell).addr()
}

fn mutable_address(cell: &mut Cell) -> usize {
    ptr::from_mut(cell).addr()
}

/// How far `later` lies past `earlier`, in cells.
fn apart(earlier: &Cell, later: &Cell) -> usize {
    address(later).wrapping_sub(address(earlier)) / size_of::<Cell>()
}

fn heaviest(cells: &[Cell]) -> Option<&Cell> {
    cells.iter().max_by_key(|cell| cell.weight)
}

fn cells(count: u32) -> Vec<Cell> {
    (0..count)
        .map(|weight| Cell {
            weight,
            mark: u16::try_from(weight).unwrap_or(u16::MAX),
        })
        .collect()
}

fn vectors() {
    let mut held = cells(4);
    let first = held.first().unwrap();
    let second = held.get(1).unwrap();
    let last = held.last().unwrap();
    println!(
        "vector {} {} {} {}",
        apart(first, second),
        apart(first, last),
        ptr::eq(second, &held[1]),
        ptr::eq(heaviest(&held).unwrap(), last)
    );
    let stepped: Vec<usize> = held.iter().map(|cell| apart(first, cell)).collect();
    let mut looped = Vec::new();
    for cell in &held {
        looped.push(address(cell));
    }
    let found = held.iter().find(|cell| cell.weight == 2).unwrap();
    println!(
        "stepped {stepped:?} {} {} {first} {:?}",
        looped
            .windows(2)
            .all(|pair| pair[1] - pair[0] == size_of::<Cell>()),
        apart(first, found),
        held.iter().copied().map(|cell| cell.weight).sum::<u32>()
    );
    let start = address(&held[0]);
    let through_mutable: Vec<usize> = held
        .iter_mut()
        .map(|cell| mutable_address(cell).wrapping_sub(start))
        .collect();
    let first_mutable = mutable_address(held.first_mut().unwrap());
    let got_mutable = mutable_address(held.get_mut(2).unwrap());
    println!(
        "mutable {through_mutable:?} {} {}",
        first_mutable == start,
        got_mutable.wrapping_sub(start)
    );
}

fn arrays() {
    let row = [Cell { weight: 1, mark: 2 }, Cell { weight: 3, mark: 4 }];
    let whole = ptr::from_ref(&row).addr();
    println!(
        "array {} {} {}",
        address(row.first().unwrap()) == whole,
        address(row.last().unwrap()).wrapping_sub(whole),
        address(&row[1]).wrapping_sub(whole)
    );
}

fn hash_maps() {
    let mut map = HashMap::new();
    for cell in cells(5) {
        map.insert(cell.weight, cell);
    }
    let entry = size_of::<(u32, Cell)>();
    let agreed = map
        .iter()
        .all(|(weight, cell)| ptr::eq(map.get(weight).unwrap(), cell));
    let mut lying: Vec<usize> = map.values().map(address).collect();
    lying.sort_unstable();
    let spaced = lying
        .windows(2)
        .all(|pair| (pair[1] - pair[0]) % entry == 0 && pair[1] > pair[0]);
    let mut set = HashSet::new();
    for cell in cells(4) {
        set.insert(cell);
    }
    let sought = Cell { weight: 2, mark: 2 };
    let member = set.get(&sought).unwrap();
    println!(
        "hash {agreed} {spaced} {} {}",
        set.iter().any(|cell| ptr::eq(cell, member)),
        set.iter().filter(|cell| !ptr::eq(*cell, member)).count()
    );
}

fn trees() {
    let mut map = BTreeMap::new();
    for cell in cells(5) {
        map.insert(cell.weight, cell);
    }
    let (_, first) = map.first_key_value().unwrap();
    let got = map.get(&3).unwrap();
    let stepped: Vec<usize> = map.values().map(|cell| apart(first, cell)).collect();
    let paired = map
        .iter()
        .all(|(weight, cell)| ptr::eq(map.get(weight).unwrap(), cell));
    let set: BTreeSet<Cell> = cells(3).into_iter().collect();
    let least = set.first().unwrap();
    let greatest = set.last().unwrap();
    println!(
        "tree {} {stepped:?} {paired} {} {}",
        apart(first, got),
        apart(least, greatest),
        ptr::eq(set.get(greatest).unwrap(), greatest)
    );
}

fn deques() {
    let mut deque = VecDeque::new();
    for cell in cells(3) {
        deque.push_back(cell);
    }
    let front = deque.front().unwrap();
    println!(
        "deque {} {} {:?}",
        apart(front, deque.get(1).unwrap()),
        apart(front, deque.back().unwrap()),
        deque
            .iter()
            .map(|cell| apart(front, cell))
            .collect::<Vec<_>>()
    );
    deque.push_front(Cell { weight: 9, mark: 9 });
    let wrapped = deque.front().unwrap();
    let next = deque.get(1).unwrap();
    println!(
        "wrapped {} {}",
        address(wrapped) > address(next),
        address(wrapped).wrapping_sub(address(next)) / size_of::<Cell>()
    );
}

/// `as_ptr` points where `&v[0]` lies, an array's in its place, and where a vector allocated
/// nothing at the alignment of its elements.
fn pointers() {
    let held = cells(3);
    let row = [Cell { weight: 1, mark: 1 }, Cell { weight: 2, mark: 2 }];
    let empty: Vec<Cell> = Vec::new();
    let room: Vec<Cell> = Vec::with_capacity(4);
    println!(
        "pointers {} {} {} {} {}",
        ptr::eq(held.as_ptr(), &held[0]),
        ptr::eq(row.as_ptr(), &row[0]),
        empty.as_ptr().addr() == align_of::<Cell>(),
        room.as_ptr().addr() == align_of::<Cell>(),
        held[1..].as_ptr().addr().wrapping_sub(held.as_ptr().addr()) == size_of::<Cell>()
    );
}

/// Integers held by value: a closure `first` hands its reference to formats where the element
/// lies, and `max` of an iterator gives the element it found, where it lies.
fn numbers() {
    let values = [5u32, 9, 2];
    let shown = values
        .first()
        .map_or_else(String::new, |value| format!("{value:p}"));
    let most = values
        .iter()
        .max()
        .map_or(0, |value| ptr::from_ref(value).addr());
    println!(
        "numbers {} {}",
        shown == format!("{:p}", &values[0]),
        most == ptr::from_ref(&values[1]).addr()
    );
}

/// A slice iterated in a closure another call is handed finds the element `first` or `last` gave
/// by where it lies.
fn in_closures() {
    let held = cells(3);
    let found = held
        .first()
        .is_some_and(|first| held.iter().any(|cell| ptr::eq(cell, first)));
    let others = held.last().map_or(0, |last| {
        held.iter().filter(|cell| !ptr::eq(*cell, last)).count()
    });
    println!("closures {found} {others}");
}

pub fn main() {
    numbers();
    pointers();
    in_closures();
    vectors();
    arrays();
    hash_maps();
    trees();
    deques();
}
