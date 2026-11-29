//! Maps whose keys hold a closure generic code takes as a function, through a type of the crate's
//! with its own `Hash`, `Eq` and `Ord`: lent mutably, so every insertion, removal and write the
//! code makes reaches the caller's map; an entry of one handed and given back; and the maps moved
//! across by value. The keys' impls count their calls, which run as often and in the order Rust's
//! do.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, btree_map, hash_map};
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering as Atomically};

static CALLS: AtomicUsize = AtomicUsize::new(0);

fn calls() -> usize {
    CALLS.swap(0, Atomically::Relaxed)
}

type Fixed = BuildHasherDefault<DefaultHasher>;

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Clone + 'static {
    move || base + by
}

#[derive(Clone)]
struct Keyed<F> {
    id: u8,
    run: F,
}

impl<F> PartialEq for Keyed<F> {
    fn eq(&self, other: &Self) -> bool {
        CALLS.fetch_add(1, Atomically::Relaxed);
        self.id == other.id
    }
}

impl<F> Eq for Keyed<F> {}

impl<F> Hash for Keyed<F> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        CALLS.fetch_add(1, Atomically::Relaxed);
        self.id.hash(state);
    }
}

impl<F> PartialOrd for Keyed<F> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<F> Ord for Keyed<F> {
    fn cmp(&self, other: &Self) -> Ordering {
        CALLS.fetch_add(1, Atomically::Relaxed);
        self.id.cmp(&other.id)
    }
}

fn key(id: u8, by: i32) -> Keyed<impl Fn() -> i32 + Clone + 'static> {
    Keyed {
        id,
        run: offset(10, by),
    }
}

fn hash_insert<F: Fn() -> i32>(
    map: &mut HashMap<Keyed<F>, u8, Fixed>,
    key: Keyed<F>,
    value: u8,
) -> Option<u8> {
    map.insert(key, value)
}

fn hash_remove<F: Fn() -> i32>(
    map: &mut HashMap<Keyed<F>, u8, Fixed>,
    key: &Keyed<F>,
) -> Option<u8> {
    map.remove(key)
}

fn hash_written<F: Fn() -> i32>(map: &mut HashMap<Keyed<F>, u8, Fixed>) -> i32 {
    let mut total = 0;
    for (key, value) in map.iter_mut() {
        *value += 1;
        total += (key.run)();
    }
    total
}

fn tree_insert<F: Fn() -> i32>(
    map: &mut BTreeMap<Keyed<F>, u8>,
    key: Keyed<F>,
    value: u8,
) -> Option<u8> {
    map.insert(key, value)
}

fn tree_remove<F: Fn() -> i32>(map: &mut BTreeMap<Keyed<F>, u8>, key: &Keyed<F>) -> Option<u8> {
    map.remove(key)
}

fn tree_written<F: Fn() -> i32>(map: &mut BTreeMap<Keyed<F>, u8>) -> i32 {
    map.iter_mut()
        .map(|(key, value)| {
            *value *= 2;
            (key.run)()
        })
        .sum()
}

fn set_removed<F: Fn() -> i32>(set: &mut BTreeSet<Keyed<F>>, key: &Keyed<F>) -> bool {
    set.remove(key)
}

fn lent() {
    let mut hashed: HashMap<_, u8, Fixed> = HashMap::default();
    hashed.insert(key(1, 1), 10);
    hashed.insert(key(2, 2), 20);
    calls();
    println!("{:?} {}", hash_insert(&mut hashed, key(3, 3), 30), calls());
    println!("{:?} {}", hash_insert(&mut hashed, key(1, 4), 11), calls());
    println!("{:?} {}", hash_remove(&mut hashed, &key(2, 0)), calls());
    println!("{} {}", hash_written(&mut hashed), calls());
    let mut ids: Vec<(u8, u8, i32)> = hashed
        .iter()
        .map(|(key, value)| (key.id, *value, (key.run)()))
        .collect();
    ids.sort_unstable_by_key(|(id, _, _)| *id);
    calls();
    println!("{ids:?} {}", hashed.get(&key(3, 0)).copied().unwrap_or(0));
    println!("{}", calls());
    let mut ordered = BTreeMap::from([(key(5, 5), 50), (key(2, 6), 20)]);
    calls();
    println!("{:?} {}", tree_insert(&mut ordered, key(4, 7), 40), calls());
    println!("{:?} {}", tree_remove(&mut ordered, &key(5, 0)), calls());
    println!("{} {}", tree_written(&mut ordered), calls());
    println!(
        "{:?} {}",
        ordered
            .iter()
            .map(|(key, value)| (key.id, *value, (key.run)()))
            .collect::<Vec<_>>(),
        calls()
    );
    let mut set = BTreeSet::from([key(1, 8), key(2, 9)]);
    calls();
    println!("{} {}", set_removed(&mut set, &key(1, 0)), calls());
    println!("{:?}", set.iter().map(|key| key.id).collect::<Vec<_>>());
}

fn hash_entry_of<F: Fn() -> i32>(
    map: &mut HashMap<Keyed<F>, u8, Fixed>,
    key: Keyed<F>,
) -> hash_map::Entry<'_, Keyed<F>, u8> {
    map.entry(key)
}

fn tree_entry_of<F: Fn() -> i32>(
    map: &mut BTreeMap<Keyed<F>, u8>,
    key: Keyed<F>,
) -> btree_map::Entry<'_, Keyed<F>, u8> {
    map.entry(key)
}

fn hash_or_insert<F: Fn() -> i32>(entry: hash_map::Entry<'_, Keyed<F>, u8>, value: u8) -> u8 {
    *entry.or_insert(value)
}

fn tree_or_insert<F: Fn() -> i32>(entry: btree_map::Entry<'_, Keyed<F>, u8>, value: u8) -> u8 {
    let key = (entry.key().run)();
    *entry.or_insert(value) + key as u8
}

fn entries() {
    let mut hashed: HashMap<_, u8, Fixed> = HashMap::default();
    hashed.insert(key(1, 1), 1);
    calls();
    *hash_entry_of(&mut hashed, key(2, 2)).or_insert(5) += 1;
    println!("{} {}", hash_or_insert(hashed.entry(key(1, 0)), 9), calls());
    println!("{:?} {}", hashed.get(&key(2, 0)), calls());
    let mut ordered = BTreeMap::from([(key(4, 4), 4)]);
    calls();
    *tree_entry_of(&mut ordered, key(3, 3)).or_insert(6) += 1;
    println!(
        "{} {}",
        tree_or_insert(ordered.entry(key(4, 0)), 9),
        calls()
    );
    println!(
        "{:?} {}",
        ordered
            .iter()
            .map(|(key, value)| (key.id, *value))
            .collect::<Vec<_>>(),
        calls()
    );
}

fn hashed_total<F: Fn() -> i32>(map: HashMap<Keyed<F>, u8, Fixed>) -> i32 {
    map.iter()
        .map(|(key, value)| (key.run)() * i32::from(*value))
        .sum()
}

fn tree_made<F: Fn() -> i32 + Clone>(first: Keyed<F>, second: Keyed<F>) -> BTreeMap<Keyed<F>, u8> {
    BTreeMap::from([(first, 1), (second, 2)])
}

fn moved() {
    let mut hashed: HashMap<_, u8, Fixed> = HashMap::default();
    hashed.insert(key(1, 1), 1);
    hashed.insert(key(2, 2), 2);
    calls();
    println!("{} {}", hashed_total(hashed), calls());
    let made = tree_made(key(9, 3), key(7, 4));
    println!("{}", calls());
    println!(
        "{:?} {:?} {}",
        made.iter()
            .map(|(key, value)| (key.id, *value, (key.run)()))
            .collect::<Vec<_>>(),
        made.get(&key(7, 0)),
        calls()
    );
}

pub fn main() {
    lent();
    entries();
    moved();
    println!("end");
}
