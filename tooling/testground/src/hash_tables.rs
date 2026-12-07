//! Covers: fixtures::hasher_maps.
//! Rust's hash table, step for step: a map with its own hasher iterates where each key's hash
//! puts it as the table grows, frees buckets, leaves tombstones and rehashes in place, counted by
//! a key that counts its hashes and comparisons; and what a hash that panics mid-operation and a
//! destructor that panics while clearing leave.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash, Hasher, RandomState};

static mut HASHES: u32 = 0;
static mut COMPARISONS: u32 = 0;
static mut PANIC_AT: u32 = 0;

fn counts() -> (u32, u32) {
    unsafe { (HASHES, COMPARISONS) }
}

pub(crate) fn reset() {
    unsafe {
        HASHES = 0;
        COMPARISONS = 0;
        PANIC_AT = 0;
    }
}

pub(crate) fn panic_after(after: u32) {
    unsafe {
        PANIC_AT = HASHES + after;
    }
}

pub(crate) fn hashed() {
    unsafe {
        HASHES += 1;
        let count = HASHES;
        if count == PANIC_AT {
            panic!("hash {count} panics");
        }
    }
}

/// A hasher whose hash is the last integer written to it.
#[derive(Clone, Copy, Default)]
struct Identity(u64);

impl Hasher for Identity {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 << 8) | u64::from(*byte);
        }
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }
}

type Placing = BuildHasherDefault<Identity>;
type Sipping = BuildHasherDefault<DefaultHasher>;

#[derive(Clone, Debug)]
struct Seeded {
    seed: u64,
}

impl BuildHasher for Seeded {
    type Hasher = Mixing;

    fn build_hasher(&self) -> Mixing {
        Mixing(self.seed)
    }
}

struct Mixing(u64);

impl Hasher for Mixing {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

#[derive(Default)]
struct Overriding;

impl BuildHasher for Overriding {
    type Hasher = Identity;

    fn build_hasher(&self) -> Identity {
        Identity::default()
    }

    fn hash_one<T: Hash>(&self, value: T) -> u64 {
        println!("own hash_one");
        value.hash(&mut self.build_hasher());
        99
    }
}

/// What `state` hashes `value` to through its bound alone: the impl's own `hash_one`, or Rust's,
/// which hashes with a hasher the state makes.
fn hashed_through<State: BuildHasher>(state: &State, value: u64) -> u64 {
    state.hash_one(value)
}

/// A state that says when it is dropped: before its map's entries, and as its map is iterated.
struct Announced(&'static str);

impl BuildHasher for Announced {
    type Hasher = DefaultHasher;

    fn build_hasher(&self) -> DefaultHasher {
        DefaultHasher::new()
    }
}

impl Drop for Announced {
    fn drop(&mut self) {
        println!("drop state {}", self.0);
    }
}

#[derive(Default)]
struct CollectedState;

impl BuildHasher for CollectedState {
    type Hasher = DefaultHasher;

    fn build_hasher(&self) -> DefaultHasher {
        DefaultHasher::new()
    }
}

impl Drop for CollectedState {
    fn drop(&mut self) {
        println!("drop collected state");
    }
}

/// A key hashed to `at`, which counts its hashes and comparisons and says when it is dropped.
#[derive(Debug)]
pub(crate) struct Counted {
    pub(crate) at: u64,
    id: u32,
}

impl PartialEq for Counted {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            COMPARISONS += 1;
        }
        self.at == other.at
    }
}

impl Eq for Counted {}

impl Hash for Counted {
    fn hash<H: Hasher>(&self, state: &mut H) {
        hashed();
        state.write_u64(self.at);
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        if self.id >= 1000 {
            println!("drop {} #{}", self.at, self.id);
        }
    }
}

pub(crate) fn counted(at: u64) -> Counted {
    Counted { at, id: 0 }
}

pub(crate) fn tagged(at: u64, id: u32) -> Counted {
    Counted { at, id }
}

#[derive(Debug)]
pub(crate) struct Value(pub(crate) u32);

impl Drop for Value {
    fn drop(&mut self) {
        if self.0 >= 1000 {
            println!("drop value {}", self.0);
        }
    }
}

fn order<K: Copy, V, S>(map: &HashMap<K, V, S>) -> Vec<K> {
    map.keys().copied().collect()
}

fn fingerprint<S>(map: &HashMap<u32, u32, S>) -> u64 {
    map.iter().fold(0u64, |acc, (key, value)| {
        acc.wrapping_mul(31)
            .wrapping_add(u64::from(*key) * 7 + u64::from(*value))
    })
}

fn returned<H: Hasher>(hasher: H) -> H {
    std::mem::ManuallyDrop::into_inner(std::mem::ManuallyDrop::new(hasher))
}

fn hash_dynamically(hasher: &mut dyn Hasher) -> u64 {
    hasher.write_u64(73);
    hasher.finish()
}

fn states() {
    let state = Overriding;
    println!("{}", state.hash_one(7u64));
    println!("{}", hashed_through(&Overriding, 7));
    let defaulted = BuildHasherDefault::<DefaultHasher>::default();
    println!(
        "{} {}",
        defaulted.hash_one(7u64),
        hashed_through(&defaulted, 7)
    );
    println!(
        "{}",
        BuildHasherDefault::<Identity>::default().hash_one(7u64)
    );
    let mut map = HashMap::with_hasher(state);
    map.insert(7u64, "seven");
    println!("{:?}", map.get(&7));
    let mut returned = returned(Identity::default());
    returned.write_u64(42);
    println!(
        "{} {} dynamic {}",
        returned.finish(),
        [Identity::default(), Identity::default()].len(),
        hash_dynamically(&mut Identity::default())
    );
    let mut seeded = HashMap::with_hasher(Seeded { seed: 7 });
    for key in ["alpha", "beta", "gamma", "delta", "epsilon"] {
        seeded.insert(key, key.len());
    }
    println!("{seeded:?} {:?}", seeded.hasher());
    let mut sized = HashMap::with_capacity_and_hasher(40, Seeded { seed: 99 });
    println!("{}", sized.capacity());
    sized.extend((0..30u16).map(|key| (key, ())));
    println!("{:?}", sized.keys().collect::<Vec<_>>());
    sized.shrink_to(10);
    println!(
        "{} {:?}",
        sized.capacity(),
        sized.keys().take(5).collect::<Vec<_>>()
    );
    sized.clear();
    sized.shrink_to_fit();
    let cloned = seeded.clone();
    println!(
        "{} {} {:?} {:?}",
        sized.capacity(),
        sized.len(),
        cloned.hasher(),
        cloned.get("gamma")
    );
}

fn sipped() {
    let mut map: HashMap<u32, &str, Sipping> = HashMap::default();
    println!("{} {}", map.len(), map.capacity());
    for key in 0..20 {
        map.insert(key * 3, "x");
        if key % 4 == 0 {
            println!("{} {:?}", map.capacity(), order(&map));
        }
    }
    println!("{map:?}");
    for key in [0, 9, 30, 57, 100] {
        println!("{key} {:?}", map.remove(&key));
    }
    map.insert(100, "y");
    map.retain(|key, _| key % 2 == 0);
    println!("{:?} {}", order(&map), map.capacity());
    *map.entry(6).or_insert("z") = "w";
    map.entry(7).or_insert("v");
    println!(
        "{:?} {:?} {}",
        map.get(&6),
        map.get(&7),
        map.contains_key(&8)
    );
    let copy = map.clone();
    println!("{} {:?}", copy == map, order(&copy) == order(&map));
    let gathered: HashMap<u32, u32, Sipping> = (0..12).map(|key| (key, key * key)).collect();
    println!("{gathered:?}");
    let mut set: HashSet<&str, Sipping> = HashSet::default();
    set.extend(["one", "two", "three", "four", "five", "six", "seven"]);
    let other: HashSet<&str, Sipping> = ["two", "six", "nine"].into_iter().collect();
    println!(
        "{set:?} {} {:?} {:?}",
        set.contains("four"),
        set.intersection(&other).collect::<Vec<_>>(),
        set.difference(&other).collect::<Vec<_>>()
    );
}

/// Twenty-eight keys side by side fill all but four of thirty-two buckets, so each taken from
/// inside the run leaves a tombstone that gives no room back.
fn tombstoned(id: u32) -> HashMap<Counted, u32, Placing> {
    let mut map: HashMap<Counted, u32, Placing> = HashMap::default();
    for at in 0..28 {
        map.insert(tagged(at, id + at as u32), at as u32);
    }
    for at in (2..28).step_by(2).chain([25, 27]) {
        map.remove(&counted(at));
    }
    map
}

fn placed() {
    reset();
    let mut map = tombstoned(0);
    println!("{} {} {:?}", map.len(), map.capacity(), counts());
    for at in [40, 41, 33, 2] {
        map.insert(counted(at), 0);
        println!("{} {} {:?}", map.len(), map.capacity(), counts());
    }
    println!("{:?}", map.keys().map(|key| key.at).collect::<Vec<_>>());
    reset();
    let mut colliding: HashMap<Counted, (), Placing> = HashMap::default();
    for step in 0..12 {
        colliding.insert(counted(step * 64), ());
    }
    println!(
        "{:?} {:?}",
        counts(),
        colliding.keys().map(|key| key.at).collect::<Vec<_>>()
    );
    println!(
        "{} {:?}",
        colliding.contains_key(&counted(11 * 64)),
        counts()
    );
    reset();
    let mut empty: HashMap<Counted, u32, Placing> = HashMap::default();
    println!(
        "{:?} {} {:?}",
        empty.get(&counted(1)),
        empty.contains_key(&counted(2)),
        counts()
    );
    println!("{:?} {:?}", empty.remove(&counted(3)), counts());
    {
        let mut announced = HashMap::with_hasher(Announced("dropped"));
        for at in [3, 1, 2] {
            announced.insert(tagged(at, 2000 + at as u32), ());
        }
        println!(
            "{:?}",
            announced.keys().map(|key| key.at).collect::<Vec<_>>()
        );
    }
    let mut set = HashSet::with_hasher(Announced("consumed"));
    set.extend([5u8, 6, 7]);
    for value in set {
        println!("{value}");
    }
    let mut looped: HashMap<Counted, (), Placing> = HashMap::default();
    for at in [7, 5, 9] {
        looped.insert(tagged(at, 4000 + at as u32), ());
    }
    for (key, ()) in looped {
        if key.at == 5 {
            break;
        }
    }
}

fn made<S: BuildHasher + Default>() -> HashMap<u32, u32, S> {
    (0..9).map(|key| (key * 11, key)).collect()
}

fn gathered<Collection: FromIterator<u8>>() -> Collection {
    [3, 1, 2].into_iter().collect()
}

fn long_run() {
    let mut map: HashMap<u32, u32, Sipping> = HashMap::default();
    let mut placing: HashMap<u32, u32, Placing> = HashMap::default();
    let mut state = 12345u32;
    for step in 0..4000u32 {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let key = (state >> 16) % 600;
        if state.is_multiple_of(3) {
            map.remove(&key);
            placing.remove(&(key * 16));
        } else {
            map.insert(key, step);
            placing.insert(key * 16, step);
        }
        if step % 500 == 499 {
            println!(
                "{} {} {} {} {}",
                map.len(),
                map.capacity(),
                fingerprint(&map),
                placing.capacity(),
                fingerprint(&placing)
            );
        }
    }
}

pub(crate) fn measured(label: &str, run: impl FnOnce()) {
    let before = counts().0;
    run();
    println!("{label}: {} hashes", counts().0 - before);
}

pub fn main() {
    states();
    sipped();
    placed();
    {
        let collected: HashSet<u8, CollectedState> = gathered();
        println!("collected {}", collected.len());
    }
    println!(
        "{} {:?}",
        made::<RandomState>().len(),
        order(&made::<Sipping>())
    );
    long_run();
}

/// A hash that panics while a table rehashes in place drops every key not yet rehashed.
pub fn panic_case_rehash_in_place() {
    reset();
    let mut map = tombstoned(1000);
    println!("{} {}", map.len(), map.capacity());
    panic_after(3);
    map.insert(counted(50), 0);
}

/// A hash that panics while a table grows leaves it as it was, dropped in the order it iterates.
pub fn panic_case_resize() {
    reset();
    let mut map: HashMap<Counted, u32, Placing> = HashMap::default();
    for at in [9, 1, 5, 3] {
        map.insert(tagged(at, 1000 + at as u32), 0);
    }
    panic_after(2);
    map.reserve(10);
}

/// Clearing drops each entry in the order the map iterates; a destructor that panics leaves the
/// rest undropped.
pub fn panic_case_clear() {
    let mut map: HashMap<u32, crate::kit::Brittle, Sipping> = HashMap::default();
    for (key, name) in (0..8).zip([
        "zero", "one", "two", "three", "four", "five", "six", "seven",
    ]) {
        map.insert(
            key,
            if key == 4 {
                crate::kit::Brittle::panicking(name)
            } else {
                crate::kit::Brittle::quiet(name)
            },
        );
    }
    println!("{:?}", order(&map));
    map.clear();
}
