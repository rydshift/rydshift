//! Hashers: the calls a value's `Hash` makes, recorded by a hasher of the crate's that keeps
//! Rust's default methods but one, and `DefaultHasher`'s values, which are Rust's SipHash.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};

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

pub fn main() {
    println!(
        "{:?}",
        recorded(&Point {
            x: 3,
            y: -1,
            label: "here"
        })
    );
    println!("{:?}", recorded(&Some(5u8)));
    println!("{:?}", recorded(&None::<u8>));
    println!("{:?}", recorded(&Ok::<u8, char>(2)));
    println!("{:?}", recorded(&(1u32, 'x', true)));
    println!("{:?}", recorded(&[1u16, 2, 3][..]));
    println!("{:?}", recorded(&vec![7u8, 8]));
    println!("{:?}", recorded(&[[1u8, 2], [3, 4]]));
    println!("{:?}", recorded(&VecDeque::from([1u8, 2])));
    println!("{:?}", recorded(&BTreeSet::from([2u8, 1])));
    println!("{:?}", recorded(&BTreeMap::from([(1u8, 'a')])));
    println!("{:?}", recorded(&Ordering::Less));
    println!("{:?}", recorded("text"));
    println!("{:?}", recorded(&String::from("owned")));
    println!("{:?}", recorded(&Shape::Dot));
    println!("{:?}", recorded(&Shape::Line(1, 2)));
    println!("{:?}", recorded(&Shape::Named { name: "n".into() }));
    println!("{:?}", recorded(&vec!['a', 'b']));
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
    let mut default = DefaultHasher::new();
    println!("{}", fed(&mut default));
    println!("{} {}", sipped(&0u8), sipped(&1u64));
    println!(
        "{} {}",
        sipped("hello"),
        sipped(&Point {
            x: 3,
            y: -1,
            label: "here"
        })
    );
    println!("{} {}", sipped(&vec![1u32, 2, 3]), sipped(&Some('c')));
    println!("{}", DefaultHasher::new().finish());
    let mut long = DefaultHasher::default();
    long.write(b"a longer message that spans several words");
    long.write(&[1, 2, 3]);
    println!("{}", long.finish());
}
