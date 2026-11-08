//! Covers: fixtures::hashers, fixtures::collection_hashes, fixtures::build_hasher_associated.
//! Hashing as Rust's: the calls a value's `Hash` makes, recorded by a hasher of the crate's that
//! keeps Rust's defaults but one (derived structs and enums, options, results, tuples, slices,
//! vectors, arrays, text, the standard collections); `DefaultHasher`'s SipHash values; and a
//! `BuildHasher` bound that fixes or projects the hasher its witness makes.

use std::cmp::Ordering;
use std::collections::hash_map::RandomState;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher};

/// A hasher that records what it is asked to write.
#[derive(Default)]
struct Recorder(Vec<String>);

impl Hasher for Recorder {
    fn finish(&self) -> u64 {
        self.0.len() as u64
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0.push(format!("{bytes:?}"));
    }

    fn write_u32(&mut self, value: u32) {
        self.0.push(format!("u32 {value}"));
    }
}

#[derive(Hash)]
struct Point {
    x: u32,
    y: i8,
    label: &'static str,
}

#[derive(Hash)]
enum Shape {
    Dot,
    Line(u8, u8),
    Named { name: String },
}

fn recorded<T: Hash + ?Sized>(value: &T) -> (u64, Vec<String>) {
    let mut recorder = Recorder::default();
    value.hash(&mut recorder);
    (recorder.finish(), recorder.0)
}

fn fed<H: Hasher>(hasher: &mut H) -> u64 {
    hasher.write_u8(1);
    hasher.write_usize(2);
    hasher.write_i32(-3);
    5u16.hash(hasher);
    hasher.finish()
}

fn sipped<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

struct LoudHasher(&'static str);

impl Hasher for LoudHasher {
    fn finish(&self) -> u64 {
        0
    }

    fn write(&mut self, _bytes: &[u8]) {}
}

impl Drop for LoudHasher {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Maker;

impl BuildHasher for Maker {
    type Hasher = LoudHasher;

    fn build_hasher(&self) -> Self::Hasher {
        LoudHasher("custom hasher")
    }
}

fn fixed<State: BuildHasher<Hasher = DefaultHasher>>(_state: State) {
    println!("fixed hasher");
}

fn same<State: BuildHasher>(hasher: State::Hasher) -> State::Hasher {
    hasher
}

fn consume<State: BuildHasher>(_hasher: State::Hasher) {
    println!("consume hasher");
}

fn finish<State: BuildHasher>(hasher: State::Hasher) -> u64 {
    hasher.finish()
}

fn records() {
    let point = Point {
        x: 3,
        y: -1,
        label: "here",
    };
    println!(
        "{:?} {:?} {:?}",
        recorded(&point),
        recorded(&Some(5u8)),
        recorded(&None::<u8>)
    );
    println!(
        "{:?} {:?}",
        recorded(&Ok::<u8, char>(2)),
        recorded(&(1u32, 'x', true))
    );
    println!(
        "{:?} {:?} {:?}",
        recorded(&[1u16, 2, 3][..]),
        recorded(&vec![7u8, 8]),
        recorded(&[[1u8, 2], [3, 4]])
    );
    println!(
        "{:?} {:?} {:?}",
        recorded(&Ordering::Less),
        recorded("text"),
        recorded(&String::from("owned"))
    );
    println!(
        "{:?} {:?} {:?}",
        recorded(&Shape::Dot),
        recorded(&Shape::Line(1, 2)),
        recorded(&Shape::Named { name: "n".into() })
    );
    println!(
        "{:?} {:?}",
        recorded(&vec!['a', 'b']),
        recorded(&VecDeque::from([1u8, 2]))
    );
    println!(
        "{:?} {:?}",
        recorded(&BTreeSet::from([2u8, 1])),
        recorded(&BTreeMap::from([(1u8, 'a')]))
    );
    let mut recorder = Recorder::default();
    println!("{} {:?}", fed(&mut recorder), recorder.0);
    let mut direct = Recorder::default();
    direct.write_u8(9);
    direct.write_i64(-2);
    Point {
        x: 1,
        y: 2,
        label: "p",
    }
    .hash(&mut direct);
    println!("{:?}", direct.0);
}

fn siphash() {
    println!("{}", fed(&mut DefaultHasher::new()));
    println!("{} {} {}", sipped(&0u8), sipped(&1u64), sipped("hello"));
    println!(
        "{} {}",
        sipped(&Point {
            x: 3,
            y: -1,
            label: "here"
        }),
        sipped(&vec![1u32, 2, 3])
    );
    println!("{} {}", sipped(&Some('c')), DefaultHasher::new().finish());
    let mut long = DefaultHasher::default();
    long.write(b"a longer message that spans several words");
    long.write(&[1, 2, 3]);
    println!("{}", long.finish());
}

pub fn main() {
    records();
    siphash();
    fixed(RandomState::new());
    let _ = same::<RandomState>(DefaultHasher::new());
    consume::<Maker>(Maker.build_hasher());
    println!("finish {}", finish::<Maker>(Maker.build_hasher()));
}
