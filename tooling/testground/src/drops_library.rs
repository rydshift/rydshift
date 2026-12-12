//! Covers: fixtures::const_destructor, fixtures::cleanup_temporaries, fixtures::collection_drops.
//! What the standard library drops, and when: each collection's removals, the closures and state
//! its calls own, and the values a panic inside one unwinds through.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hint::black_box;
use std::rc::Rc;

use crate::kit::{Loud, mark, owning};

/// A const argument carried into drop glue: each instantiation's destructor sees its own.
struct Buffer<const N: usize>(&'static str);

impl<const N: usize> Drop for Buffer<N> {
    fn drop(&mut self) {
        println!("drop {} of {}", self.0, N);
    }
}

fn buffer<const N: usize>(label: &'static str) -> Buffer<N> {
    Buffer(label)
}

/// A destructor whose impl lists its constants in another order than the type does.
struct Span<const FROM: u8, const TO: i32>;

impl<const END: i32, const START: u8> Drop for Span<START, END> {
    fn drop(&mut self) {
        println!("drop {START} to {END}");
    }
}

/// A value of a constant inside a type generic over that constant and over what else it holds.
struct Cased<const N: usize, Held> {
    _buffer: Buffer<N>,
    _held: Held,
}

fn nested<const N: usize, const M: usize>() {
    let pair = (buffer::<N>("first of two"), buffer::<M>("second of two"));
    drop(Some(pair));
    drop(vec![
        [buffer::<M>("in an array")],
        [buffer::<M>("beside it")],
    ]);
    drop(Cased::<N, _> {
        _buffer: buffer("own"),
        _held: (buffer::<M>("held"), buffer::<7>("fixed")),
    });
    drop(Span::<1, -2>);
    drop(Box::new((Span::<3, 4>, N)));
}

/// A trait an impl of which names a constant inside its `Self`, called through a bound.
trait Kept {
    fn kept(self) -> &'static str;
}

impl<const N: usize> Kept for (Buffer<N>, u8) {
    fn kept(self) -> &'static str {
        self.0.0
    }
}

impl<const N: usize, Held: FnOnce()> Kept for (Buffer<N>, Held) {
    fn kept(self) -> &'static str {
        (self.1)();
        self.0.0
    }
}

fn keep<Value: Kept>(value: Value, unused: Value) {
    let kept = value.kept();
    println!("kept {kept}");
    drop(unused);
}

fn kept_at<const N: usize>() {
    keep((buffer::<N>("kept"), 1), (buffer("unused"), 2));
    let said = || println!("said");
    keep((buffer::<N>("called"), said), (buffer("uncalled"), said));
}

/// An iterator that says when it is dropped, made by a type's own `IntoIterator`.
pub struct Countdown(pub u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let value = self.0;
        self.0 = self.0.saturating_sub(1);
        (value != 0).then_some(value)
    }
}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop countdown {}", self.0);
    }
}

struct Two;

impl IntoIterator for Two {
    type Item = u8;
    type IntoIter = Countdown;

    fn into_iter(self) -> Countdown {
        Countdown(2)
    }
}

fn owned_closures() {
    drop(buffer::<3>("small"));
    drop(buffer::<64>("large"));
    let mut filled = [Loud("old one"), Loud("old two")];
    filled.fill_with(owning!("fill closure", || Loud("filled")));
    drop(filled);
    let cell = Cell::new(Loud("cell old"));
    cell.set(Loud("cell new"));
    drop(cell.into_inner());
    let adapted = [1, 2]
        .into_iter()
        .map(owning!("adapter closure", |value| value));
    drop(adapted);
    let found = Countdown(3).any(owning!("consumer closure", |value| value == 2));
    println!("found {found}");
    let scanned = [1].into_iter().scan(vec![Loud("scan state")], |state, _| {
        state.push(Loud("scan pushed"));
        Some(1)
    });
    drop(scanned);
    drop(
        [2].into_iter()
            .scan(Loud("scan value state"), |_, value| Some(value)),
    );
    let smallest = [2, 1]
        .into_iter()
        .min_by_key(owning!("key closure", |value| {
            Loud(if *value == 1 { "key one" } else { "key two" })
        }));
    println!("smallest {smallest:?} made {:?}", Two.into_iter().next());
    let made: [Loud; 2] = std::array::from_fn(owning!("from fn closure", |_| Loud("from fn")));
    drop(made);
    drop([Loud("array one"), Loud("array two")].map(|value| Loud(value.0)));
    let chosen = std::cmp::min_by_key(
        Loud("left"),
        Loud("right"),
        owning!("choice closure", |value| Loud(value.0)),
    );
    println!("chosen {}", chosen.0);
    drop(chosen);
    drop(std::cmp::max_by(
        Loud("max by left"),
        Loud("max by right"),
        Ord::cmp,
    ));
    drop(std::cmp::min_by(
        Loud("min by left"),
        Loud("min by right"),
        Ord::cmp,
    ));
    drop(std::cmp::max_by_key(
        Loud("max key left"),
        Loud("max key right"),
        |value| Loud(value.0),
    ));
    let inspected = Some(1).inspect(owning!("inspect closure", |_| ()));
    let mut values = [3, 1, 2];
    let (_, selected, _) =
        values.select_nth_unstable_by_key(1, owning!("selection closure", |value| *value));
    println!("inspected {inspected:?} selected {selected}");
}

fn sequences() {
    let mut values = vec![Loud("vec clear a"), Loud("vec clear b")];
    values.clear();
    mark("vec clear");
    let mut values = vec![
        Loud("vec keep"),
        Loud("vec truncate a"),
        Loud("vec truncate b"),
    ];
    values.truncate(1);
    mark("vec truncate");
    let mut values = vec![Loud("vec retain a"), Loud("vec retain b")];
    values.retain(owning!("vec retain closure", |value| value
        .0
        .ends_with('b')));
    mark("vec retain");
    let mut values = vec![Loud("vec retain mut a"), Loud("vec retain mut b")];
    values.retain_mut(owning!("vec retain mut closure", |value| value
        .0
        .ends_with('b')));
    mark("vec retain_mut");
    let mut values = vec![Loud("same"), Loud("same"), Loud("different")];
    values.dedup();
    mark("vec dedup");
    let mut values = vec![Loud("key a"), Loud("key a"), Loud("key b")];
    values.dedup_by_key(owning!("vec dedup key closure", |value| value.0));
    mark("vec dedup_by_key");
    let mut values = vec![Loud("by a"), Loud("by a"), Loud("by b")];
    values.dedup_by(owning!("vec dedup by closure", |later, earlier| later.0
        == earlier.0));
    mark("vec dedup_by");
    let mut values = vec![Loud("resize keep"), Loud("resize drop")];
    values.resize(1, Loud("resize value"));
    mark("vec resize");
    let mut values = vec![Loud("resize with keep"), Loud("resize with drop")];
    values.resize_with(1, owning!("vec resize with closure", || Loud("unused")));
    mark("vec resize_with");
    {
        let mut values = vec![Loud("splice a"), Loud("splice b"), Loud("splice c")];
        let mut splice = values.splice(0..2, [Loud("splice new")]);
        drop(splice.next());
        mark("vec splice next");
    }
    mark("vec splice dropped");
    {
        let mut values = vec![Loud("drain a"), Loud("drain b"), Loud("drain c")];
        let mut drain = values.drain(..);
        drop(drain.next());
        mark("vec drain next");
    }
    mark("vec drain dropped");
    let mut deque = VecDeque::from([Loud("deque clear a"), Loud("deque clear b")]);
    deque.clear();
    mark("deque clear");
    let mut deque = VecDeque::from([Loud("deque keep"), Loud("deque truncate")]);
    deque.truncate(1);
    mark("deque truncate");
    let mut deque = VecDeque::from([Loud("deque retain a"), Loud("deque retain b")]);
    deque.retain(owning!("deque retain closure", |value| value
        .0
        .ends_with('b')));
    mark("deque retain");
    {
        let mut deque = VecDeque::from([Loud("deque drain a"), Loud("deque drain b")]);
        let mut drain = deque.drain(..);
        drop(drain.next());
        mark("deque drain next");
    }
    mark("deque drain dropped");
    {
        let mut iterator = vec![Loud("iter a"), Loud("iter b"), Loud("iter c")].into_iter();
        drop(iterator.next());
        mark("iterator partial");
    }
    mark("iterator dropped");
    {
        let mut skipped = vec![Loud("skip a"), Loud("skip b"), Loud("skip c")]
            .into_iter()
            .skip(2);
        drop(skipped.next());
        mark("skip next");
    }
    mark("skip dropped");
    {
        let mut filtered = vec![Loud("filter a"), Loud("filter b"), Loud("filter c")]
            .into_iter()
            .filter(|value| value.0.ends_with('b'));
        drop(filtered.next());
        mark("filter next");
    }
    mark("filter dropped");
    {
        let mut taken = vec![Loud("take a"), Loud("take b"), Loud("take c")]
            .into_iter()
            .take(1);
        drop(taken.next());
        mark("take next");
    }
    mark("take dropped");
}

fn keyed() {
    let mut map = HashMap::new();
    map.insert(Loud("hash key"), Loud("hash old"));
    map.extend([(Loud("hash key"), Loud("hash new"))]);
    mark("hash extend");
    map.clear();
    mark("hash clear");
    map.insert(Loud("hash retain a"), Loud("hash retain value a"));
    map.retain(owning!("hash retain closure", |key, _value| key
        .0
        .ends_with('z')));
    mark("hash retain");
    let _ = map
        .entry(Loud("hash vacant"))
        .or_insert_with(owning!("hash or insert closure", || Loud("hash inserted")));
    mark("hash or_insert_with");
    drop(
        map.entry(Loud("hash vacant"))
            .and_modify(owning!("hash modify closure", |value| {
                value.0 = "hash modified";
            })),
    );
    mark("hash and_modify");
    let mut tree = BTreeMap::new();
    tree.insert(Loud("btree key a"), Loud("btree value a"));
    tree.insert(Loud("btree key b"), Loud("btree value b"));
    tree.retain(owning!("btree retain closure", |key, _value| key
        .0
        .ends_with('b')));
    mark("btree retain");
    let _ =
        tree.entry(Loud("btree vacant"))
            .or_insert_with_key(owning!("btree key closure", |key| {
                let _ = key;
                Loud("btree inserted")
            }));
    mark("btree or_insert_with_key");
    tree.extend([(Loud("btree key b"), Loud("btree value new"))]);
    mark("btree extend");
    let mut other = BTreeMap::from([(Loud("btree key b"), Loud("btree append"))]);
    tree.append(&mut other);
    mark("btree append");
    let mut values_only = BTreeMap::from([("plain key", Loud("btree value only"))]);
    values_only.clear();
    mark("btree value glue");
    let mut keys_only = BTreeMap::from([(Loud("btree key only"), 1)]);
    keys_only.clear();
    mark("btree key glue");
    let mut hash_set = HashSet::from([Loud("hash set same")]);
    hash_set.extend([Loud("hash set same")]);
    mark("hash set extend");
    hash_set.retain(owning!("hash set retain closure", |value| value
        .0
        .ends_with("same")));
    mark("hash set retain");
    hash_set.clear();
    mark("hash set clear");
    let mut set = BTreeSet::new();
    set.insert(Loud("set same"));
    set.insert(Loud("set same"));
    mark("set insert");
    set.extend([Loud("set same"), Loud("set other")]);
    mark("set extend");
    set.retain(owning!("set retain closure", |value| value
        .0
        .ends_with("other")));
    mark("set retain");
    set.clear();
    mark("set clear");
    let mut left = BTreeSet::from([Loud("set append same")]);
    left.append(&mut BTreeSet::from([Loud("set append same")]));
    mark("set append");
    let mut heap = BinaryHeap::from([Loud("heap a"), Loud("heap b")]);
    heap.retain(owning!("heap retain closure", |value| value
        .0
        .ends_with('b')));
    mark("heap retain");
    heap.clear();
    mark("heap clear");
    {
        let mut heap = BinaryHeap::from([Loud("heap drain a"), Loud("heap drain b")]);
        let mut drain = heap.drain();
        drop(drain.next());
        mark("heap drain next");
    }
    mark("heap drain dropped");
    let mut option = Some(Loud("option old"));
    let _held = option.insert(Loud("option new"));
    mark("option insert");
    drop(option);
    let mut option = Some(Loud("option replace old"));
    drop(option.replace(Loud("option replace new")));
    mark("option replace");
    drop(option.take());
    mark("option take");
    let mut left = Loud("mem left");
    let mut right = Loud("mem right");
    std::mem::swap(&mut left, &mut right);
    drop(std::mem::replace(&mut left, Loud("mem replacement")));
    mark("mem moves");
    let shared = Rc::new(7);
    let mut counts = vec![shared.clone(), shared.clone(), shared.clone()];
    println!("rc before {}", Rc::strong_count(&shared));
    counts.truncate(1);
    println!("rc after {}", Rc::strong_count(&shared));
}

pub fn main() {
    nested::<5, 6>();
    kept_at::<8>();
    owned_closures();
    sequences();
    keyed();
}

pub fn panic_case_array_map() {
    let _ = [Loud("first"), Loud("panic input"), Loud("remaining")].map(|value| {
        if black_box(value.0) == "panic input" {
            panic!("array map");
        }
        Loud("mapped")
    });
}

pub fn panic_case_min_by_key() {
    let _ = std::cmp::min_by_key(
        Loud("left"),
        Loud("right"),
        owning!("panicking choice closure", |value| {
            if black_box(value.0) == "left" {
                panic!("choice key");
            }
            Loud("key")
        }),
    );
}

pub fn panic_case_max_by() {
    let _ = std::cmp::max_by(Loud("left"), Loud("right"), |_, _| panic!("max comparison"));
}

pub fn panic_case_min_by() {
    let _ = std::cmp::min_by(Loud("left"), Loud("right"), |_, _| panic!("min comparison"));
}

pub fn panic_case_max_by_key() {
    let _ = std::cmp::max_by_key(Loud("left"), Loud("right"), |value| {
        if black_box(value.0) == "left" {
            panic!("max key");
        }
        Loud("key")
    });
}

pub fn panic_case_iterator_closure() {
    let _ = Countdown(2).any(owning!("panicking closure", |value| {
        if black_box(value) == 1 {
            panic!("iterator closure");
        }
        false
    }));
}
