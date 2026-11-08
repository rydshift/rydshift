//! Covers: fixtures::generic_tables, fixtures::trait_own_layouts, fixtures::type_id_traits,
//! fixtures::tabled_layouts.
//! Generic code handed what its type parameters build: hash tables whose starting buckets follow
//! from their entries' size, made in generic code, through `Default` and through a blanket impl
//! at every iterator; a trait method sorting what its own parameters build, its default and an
//! override, directly, through a bound, from generic code and as a function value; and `TypeId`
//! of types built of parameters, with its `Debug`, order and hash, and a panic payload's; and a
//! method reading the size, identity and growth of a projection built of its impl's parameter
//! and its own both, a const parameter of its own among them.

use std::any::{Any, TypeId};
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Debug;
use std::hash::{DefaultHasher, Hash, Hasher};

fn grown<K: Hash + Eq + Clone + Ord + Debug, V: Clone + Debug>(keys: &[K], value: V) {
    let mut map: HashMap<K, V> = HashMap::new();
    let mut set: HashSet<K> = HashSet::with_capacity(1);
    let mut pairs: HashMap<(K, u8), Option<V>> = HashMap::default();
    let mut capacities = Vec::new();
    for key in keys {
        map.insert(key.clone(), value.clone());
        set.insert(key.clone());
        pairs.insert((key.clone(), 1), Some(value.clone()));
        capacities.push((map.capacity(), set.capacity(), pairs.capacity()));
    }
    let mut entries: Vec<(&K, &V)> = map.iter().collect();
    entries.sort_by(|left, right| left.0.cmp(right.0));
    println!("{capacities:?} {entries:?} {}", pairs.len());
}

struct Index<K: Hash + Eq> {
    seen: HashMap<K, ()>,
}

impl<K: Hash + Eq> Default for Index<K> {
    fn default() -> Self {
        Index {
            seen: HashMap::default(),
        }
    }
}

fn indexed<K: Hash + Eq + Clone>(keys: &[K]) -> Vec<usize> {
    let mut index: Index<K> = Index::default();
    keys.iter()
        .map(|key| {
            index.seen.insert(key.clone(), ());
            index.seen.capacity()
        })
        .collect()
}

trait Tallied: Iterator + Sized {
    fn distinct(self) -> HashSet<Self::Item>
    where
        Self::Item: Hash + Eq,
    {
        self.collect()
    }

    fn tallied(self) -> HashMap<Self::Item, usize>
    where
        Self::Item: Hash + Eq,
    {
        let mut tallies = HashMap::new();
        for item in self {
            *tallies.entry(item).or_insert(0) += 1;
        }
        tallies
    }

    fn tallied_positions(self) -> Vec<((usize, Self::Item), usize)>
    where
        Self::Item: Hash + Eq + Ord,
    {
        let tallies = self.enumerate().tallied();
        println!("positions {}", tallies.capacity());
        let mut entries: Vec<((usize, Self::Item), usize)> = tallies.into_iter().collect();
        entries.sort();
        entries
    }
}

impl<T: Iterator> Tallied for T {}

fn tallied_one<T: Hash + Eq + Ord + Copy + Debug>(item: T) {
    println!(
        "{} {} {:?}",
        [item].into_iter().distinct().capacity(),
        [item].into_iter().tallied().capacity(),
        [item, item].into_iter().tallied_positions()
    );
}

fn tables() {
    let bytes: Vec<u8> = (0..20).collect();
    let pairs: Vec<u16> = (0..20).collect();
    let wide: Vec<u64> = (0..20).collect();
    grown(&bytes, ());
    grown(&bytes, 7u8);
    grown(&pairs, ());
    grown(&pairs, [0u8; 2]);
    grown(&wide, ());
    grown(&wide, String::from("value"));
    println!(
        "{:?} {:?} {:?}",
        indexed(&bytes),
        indexed(&pairs),
        indexed(&wide)
    );
    tallied_one(());
    tallied_one(7u8);
    tallied_one(7u16);
    tallied_one([7u8; 3]);
    tallied_one(7u64);
}

/// A key that says when it is compared.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Logged(u32);

impl PartialOrd for Logged {
    fn partial_cmp(&self, other: &Logged) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Logged {
    fn cmp(&self, other: &Logged) -> Ordering {
        print!("{}-{} ", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

trait Ranking {
    fn values(&self) -> Vec<u32>;

    fn ranked<K: Ord + Copy + Debug, F: Fn(u32) -> K>(&self, key: F) -> Vec<(K, u32)> {
        let mut keys: Vec<K> = self.values().into_iter().map(&key).collect();
        keys.sort();
        println!();
        println!("keys {keys:?}");
        let mut pairs: Vec<(K, u32)> = self
            .values()
            .into_iter()
            .map(|value| (key(value), value))
            .collect();
        pairs.sort_unstable();
        println!();
        pairs
    }
}

struct Plain(Vec<u32>);

impl Ranking for Plain {
    fn values(&self) -> Vec<u32> {
        self.0.clone()
    }
}

struct Overriding(Vec<u32>);

impl Ranking for Overriding {
    fn values(&self) -> Vec<u32> {
        self.0.clone()
    }

    #[expect(
        clippy::unnecessary_sort_by,
        reason = "a comparator, so the override needs a layout the default does not"
    )]
    fn ranked<K: Ord + Copy + Debug, F: Fn(u32) -> K>(&self, key: F) -> Vec<(K, u32)> {
        let mut flipped: Vec<(u32, K)> = self
            .values()
            .into_iter()
            .map(|value| (value, key(value)))
            .collect();
        flipped.sort_by(|left, right| right.1.cmp(&left.1));
        println!();
        let mut triples: Vec<[K; 3]> = flipped.iter().map(|(_, key)| [*key; 3]).collect();
        triples.sort();
        println!();
        flipped
            .into_iter()
            .map(|(value, key)| (key, value))
            .collect()
    }
}

fn through_bound<R: Ranking>(ranking: &R) -> Vec<(Logged, u32)> {
    ranking.ranked(|value| Logged(value % 7))
}

fn handed_on<R: Ranking, K: Ord + Copy + Debug>(
    ranking: &R,
    key: impl Fn(u32) -> K,
) -> Vec<(K, u32)> {
    ranking.ranked(key)
}

fn by_six(value: u32) -> Logged {
    Logged(value % 6)
}

fn ranks() {
    let values = vec![
        17, 3, 25, 8, 11, 30, 2, 19, 6, 14, 27, 1, 22, 9, 16, 4, 28, 12, 20, 5,
    ];
    let plain = Plain(values.clone());
    println!("concrete {:?}", plain.ranked(|value| Logged(value % 5)));
    println!("bound {:?}", through_bound(&plain));
    println!(
        "handed {:?}",
        handed_on(&plain, |value| (Logged(value % 3), value as u8))
    );
    let overriding = Overriding(values);
    println!(
        "overriding {:?}",
        overriding.ranked(|value| Logged(value % 4))
    );
    println!("overriding bound {:?}", through_bound(&overriding));
    #[expect(
        clippy::type_complexity,
        reason = "the method named as a value at a function pointer's type"
    )]
    let taken: fn(&Plain, fn(u32) -> Logged) -> Vec<(Logged, u32)> = Plain::ranked;
    println!("taken {:?}", taken(&plain, by_six));
    println!(
        "overriding handed {:?}",
        handed_on(&overriding, |value| Logged(value / 3))
    );
}

pub struct Marker;

pub struct Wrapped<T>(pub T);

fn identity_of<T: Any>(_value: &T) -> TypeId {
    TypeId::of::<T>()
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn least<T: Ord + Copy>(values: &[T]) -> Option<T> {
    values.iter().copied().min()
}

fn vector_identity<T: 'static>() -> TypeId {
    TypeId::of::<Vec<T>>()
}

fn nested_identity<T: 'static>() -> TypeId {
    vector_identity::<Option<T>>()
}

fn pair_identity<T: 'static, U: 'static>() -> TypeId {
    TypeId::of::<(T, Option<U>)>()
}

fn holds_boxed<T: 'static>(value: &dyn Any) -> bool {
    value.downcast_ref::<Box<T>>().is_some()
}

fn identities() {
    println!(
        "generic {} {} {} {}",
        vector_identity::<u8>() == TypeId::of::<Vec<u8>>(),
        vector_identity::<u8>() == TypeId::of::<Vec<u16>>(),
        nested_identity::<u16>() == TypeId::of::<Vec<Option<u16>>>(),
        pair_identity::<u8, String>() == TypeId::of::<(u8, Option<String>)>()
    );
    println!(
        "{:?} {:?}",
        vector_identity::<String>(),
        nested_identity::<i64>()
    );
    let boxed: Box<dyn Any> = Box::new(Box::new(3_u8));
    println!(
        "{} {}",
        holds_boxed::<u8>(boxed.as_ref()),
        holds_boxed::<u16>(boxed.as_ref())
    );
    let identities = [
        TypeId::of::<u8>(),
        TypeId::of::<i64>(),
        TypeId::of::<char>(),
        TypeId::of::<&'static str>(),
        TypeId::of::<String>(),
        TypeId::of::<Vec<u8>>(),
        TypeId::of::<Option<String>>(),
        TypeId::of::<[u16; 3]>(),
        TypeId::of::<(u8, char)>(),
    ];
    for identity in &identities {
        println!(
            "{identity:?} {identity:#?} [{identity:>60?}] {}",
            hashed(identity)
        );
    }
    println!(
        "{} {}",
        identity_of(&Wrapped(3u8)) == TypeId::of::<Wrapped<u8>>(),
        identity_of(&Wrapped(3u8)) == TypeId::of::<Wrapped<u16>>()
    );
    let own = [
        TypeId::of::<Marker>(),
        TypeId::of::<Wrapped<String>>(),
        TypeId::of::<Vec<Marker>>(),
    ];
    for identity in &own {
        println!(
            "{} {} {}",
            format!("{identity:?}").len(),
            own.iter().filter(|other| *other == identity).count(),
            *identity == identity_of(&Marker)
        );
    }
    let mut sorted = identities.to_vec();
    sorted.sort();
    println!("sorted {sorted:?}");
    for pair in identities.windows(2) {
        if let [first, second] = pair {
            println!("{:?} {:?}", first.cmp(second), first.partial_cmp(second));
        }
    }
    let ordered: BTreeSet<TypeId> = identities.iter().copied().collect();
    let seen: HashSet<TypeId> = identities.iter().chain(&identities).copied().collect();
    println!("least {:?} {ordered:?} {}", least(&identities), seen.len());
    let literal = std::panic::catch_unwind(|| panic!("plain")).err();
    let formatted = std::panic::catch_unwind(|| panic!("formatted {}", 3)).err();
    for payload in [literal, formatted].into_iter().flatten() {
        let identity = (*payload).type_id();
        println!(
            "{identity:?} {} {}",
            identity == TypeId::of::<&'static str>(),
            identity == TypeId::of::<String>()
        );
    }
}

trait Pair<U> {
    type Out;
}

impl<U> Pair<U> for u16 {
    type Out = (u16, U, u64);
}

impl<U> Pair<U> for u8 {
    type Out = Option<U>;
}

trait Gather {
    type Inner;

    fn gather<U: 'static>(&self) -> String
    where
        Self::Inner: Pair<U>,
        <Self::Inner as Pair<U>>::Out: 'static;
}

struct Holder<T>(T);

impl<T> Gather for Holder<T> {
    type Inner = T;

    fn gather<U: 'static>(&self) -> String
    where
        T: Pair<U>,
        <T as Pair<U>>::Out: 'static,
    {
        let mut grown: Vec<<T as Pair<U>>::Out> = Vec::new();
        grown.reserve(3);
        format!(
            "{} {} {}",
            size_of::<<T as Pair<U>>::Out>(),
            TypeId::of::<<T as Pair<U>>::Out>() == TypeId::of::<Option<u32>>(),
            grown.capacity()
        )
    }
}

fn gathered_through<G: Gather>(gathered: &G) -> String
where
    G::Inner: Pair<u32> + Pair<u8>,
    <G::Inner as Pair<u32>>::Out: 'static,
    <G::Inner as Pair<u8>>::Out: 'static,
{
    format!("{} | {}", gathered.gather::<u32>(), gathered.gather::<u8>())
}

trait Lane<const N: usize> {
    type Out;
}

impl<const N: usize> Lane<N> for u16 {
    type Out = [u16; N];
}

impl<const N: usize> Lane<N> for u8 {
    type Out = ([u8; N], u32);
}

trait Lanes {
    type Inner;

    fn lanes<const N: usize>(&self) -> usize
    where
        Self::Inner: Lane<N>;
}

impl<T> Lanes for Holder<T> {
    type Inner = T;

    fn lanes<const N: usize>(&self) -> usize
    where
        T: Lane<N>,
    {
        size_of::<<T as Lane<N>>::Out>()
    }
}

fn laned<L: Lanes>(laned: &L) -> String
where
    L::Inner: Lane<3> + Lane<5>,
{
    format!("{} {}", laned.lanes::<3>(), laned.lanes::<5>())
}

fn tabled() {
    println!("{}", Holder(1_u16).gather::<u32>());
    println!("{}", gathered_through(&Holder(1_u16)));
    println!("{}", gathered_through(&Holder(2_u8)));
    println!("{} | {}", laned(&Holder(1_u16)), laned(&Holder(2_u8)));
}

pub fn main() {
    tables();
    ranks();
    identities();
    tabled();
}
