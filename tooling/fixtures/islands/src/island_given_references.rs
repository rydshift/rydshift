//! Shared references an island gives back, each compared with the program's own by where it lies: to
//! a field of what it was lent, an array's element, a tuple's part, an option's payload, a field of
//! an enum's variant, what a box holds and a vector's element; to an element of a slice lent; into
//! an `Rc` both hold; to the island's own static; to a key, a value or an element of each
//! collection; and to what the call changed.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
use std::ptr;
use std::rc::Rc;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: `pointer` was made from `value`, which is alive.
        let _read = unsafe { pointer.read() };
    };
}

/// A number the program reads the address of, after a byte: its offset is the struct's own.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Reading {
    pub unit: u8,
    pub level: u32,
}

/// Readings in each way a struct holds one.
#[derive(Debug)]
pub struct Station {
    pub code: u16,
    pub main: Reading,
    pub row: [Reading; 3],
    pub pair: (u8, Reading),
    pub spare: Option<Reading>,
    pub state: State,
    pub boxed: Box<Reading>,
    pub log: Vec<Reading>,
}

/// A reading of one of two kinds, each its own fields before it.
#[derive(Debug)]
pub enum State {
    Idle(u64, Reading),
    Busy { since: u16, reading: Reading },
}

fn reading(level: u32) -> Reading {
    Reading { unit: 1, level }
}

fn station(level: u32) -> Station {
    Station {
        code: 4,
        main: reading(level),
        row: [10, 11, 12].map(reading),
        pair: (2, reading(20)),
        spare: Some(reading(30)),
        state: State::Busy {
            since: 5,
            reading: reading(40),
        },
        boxed: Box::new(reading(50)),
        log: vec![reading(60), reading(61)],
    }
}

/// The part of the station `which` names.
pub fn part(station: &Station, which: u8) -> Option<&Reading> {
    set_aside!();
    match which {
        0 => Some(&station.main),
        1 => station.row.get(2),
        2 => Some(&station.pair.1),
        3 => station.spare.as_ref(),
        4 => match &station.state {
            State::Idle(_, reading) | State::Busy { reading, .. } => Some(reading),
        },
        5 => Some(&station.boxed),
        6 => station.log.last(),
        _ => None,
    }
}

/// The number in the reading, a value the program holds by value.
pub fn level(reading: &Reading) -> &u32 {
    set_aside!();
    &reading.level
}

/// The first reading above `floor`.
pub fn above(readings: &[Reading], floor: u32) -> Option<&Reading> {
    set_aside!();
    readings.iter().find(|reading| reading.level > floor)
}

/// The largest number of a run.
pub fn largest(numbers: &[u32]) -> Option<&u32> {
    set_aside!();
    numbers.iter().max()
}

/// The reading an `Rc` holds, and the number in it.
pub fn shared(reading: &Rc<Reading>) -> (&Reading, &u32) {
    set_aside!();
    (reading, &reading.level)
}

/// The reading the island keeps, and the number in it.
pub fn kept() -> (&'static Reading, &'static u32) {
    set_aside!();
    static KEPT: Reading = Reading { unit: 9, level: 90 };
    (&KEPT, &KEPT.level)
}

/// A key and a value of a map, by the key.
pub fn hashed(map: &HashMap<u32, Reading>, key: u32) -> Option<(&u32, &Reading)> {
    set_aside!();
    map.get_key_value(&key)
}

pub fn ordered(map: &BTreeMap<u32, u64>, key: u32) -> Option<(&u32, &u64)> {
    set_aside!();
    map.get_key_value(&key)
}

pub fn members<'set>(
    hashed: &'set HashSet<u32>,
    ordered: &'set BTreeSet<u32>,
    member: u32,
) -> (Option<&'set u32>, Option<&'set u32>) {
    set_aside!();
    (hashed.get(&member), ordered.get(&member))
}

pub fn ends<'held>(
    deque: &'held VecDeque<u32>,
    list: &'held LinkedList<u32>,
    heap: &'held BinaryHeap<u32>,
) -> (Option<&'held u32>, Option<&'held u32>, Option<&'held u32>) {
    set_aside!();
    (deque.back(), list.back(), heap.peek())
}

/// Changes the reading, and gives back a shared reference to the number it changed.
pub fn raised(reading: &mut Reading) -> &u32 {
    set_aside!();
    reading.level = reading.level.wrapping_add(1);
    &reading.level
}

fn same<Held>(given: Option<&Held>, own: Option<&Held>) -> bool {
    given.is_some() && given.map(ptr::from_ref) == own.map(ptr::from_ref)
}

pub fn main() {
    let station = station(7);
    let held = match &station.state {
        State::Idle(_, reading) | State::Busy { reading, .. } => reading,
    };
    let own = [
        &station.main,
        &station.row[2],
        &station.pair.1,
        station.spare.as_ref().unwrap_or(&station.main),
        held,
        &station.boxed,
        &station.log[1],
    ];
    for (which, own) in (0..).zip(own) {
        let given = part(&station, which);
        println!("part {which}: {given:?} {}", same(given, Some(own)));
    }
    println!("no part: {:?}", part(&station, 9));
    let number = level(&station.main);
    let past = ptr::from_ref(number)
        .addr()
        .wrapping_sub(ptr::from_ref(&station.main).addr());
    println!(
        "level: {number} {} {}",
        ptr::eq(number, &station.main.level),
        past < 8
    );
    let readings = [1, 5, 9].map(reading);
    println!("above: {}", same(above(&readings[1..], 5), readings.last()));
    let numbers = vec![4_u32, 8, 2];
    println!(
        "largest: {:?} {}",
        largest(&numbers),
        same(largest(&numbers), numbers.get(1))
    );
    let counted = Rc::new(reading(70));
    let (whole, number) = shared(&counted);
    println!(
        "shared: {whole:?} {number} {} {}",
        ptr::eq(whole, &*counted),
        ptr::eq(number, &counted.level)
    );
    let (whole, number) = kept();
    let past = ptr::from_ref(number)
        .addr()
        .wrapping_sub(ptr::from_ref(whole).addr());
    println!(
        "kept: {whole:?} {number} {} {} {}",
        past < 8,
        ptr::eq(kept().0, whole),
        ptr::eq(whole, &station.main)
    );
    let map: HashMap<u32, Reading> = [3, 4, 5].map(|key| (key, reading(key))).into();
    let own = map.get_key_value(&4);
    let given = hashed(&map, 4);
    println!(
        "hashed: {given:?} {} {}",
        same(given.map(|entry| entry.0), own.map(|entry| entry.0)),
        same(given.map(|entry| entry.1), own.map(|entry| entry.1))
    );
    let map: BTreeMap<u32, u64> = (0..20).map(|key| (key, u64::from(key) * 3)).collect();
    let own = map.get_key_value(&13);
    let given = ordered(&map, 13);
    println!(
        "ordered: {given:?} {} {}",
        same(given.map(|entry| entry.0), own.map(|entry| entry.0)),
        same(given.map(|entry| entry.1), own.map(|entry| entry.1))
    );
    let set: HashSet<u32> = [6, 7].into();
    let tree: BTreeSet<u32> = [6, 7].into();
    let (first, second) = members(&set, &tree, 7);
    println!(
        "members: {} {}",
        same(first, set.get(&7)),
        same(second, tree.get(&7))
    );
    let deque: VecDeque<u32> = [1, 2, 3].into();
    let list: LinkedList<u32> = [1, 2, 3].into();
    let heap: BinaryHeap<u32> = [1, 3, 2].into();
    let (back, last, top) = ends(&deque, &list, &heap);
    println!(
        "ends: {back:?} {} {last:?} {} {top:?} {}",
        same(back, deque.back()),
        same(last, list.back()),
        same(top, heap.peek())
    );
    let mut changed = reading(1);
    let at = ptr::from_ref(&changed.level).addr();
    let number = raised(&mut changed);
    println!("raised: {number} {}", ptr::from_ref(number).addr() == at);
    println!("after: {changed:?}");
}
