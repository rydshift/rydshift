//! Bounds by standard traits whose methods generic code calls through the record its bound
//! hands it: `Deref` and `DerefMut`, `IndexMut`, `TryFrom` and `TryInto`, `FromIterator` and
//! `Error`, each by an impl of the standard library's and of the crate's.

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::error::Error;
use std::fmt::{self, Display};
use std::ops::{Deref, DerefMut, IndexMut};
use std::sync::Arc;

struct Shown<T: Display>(T);

impl<T: Display> Deref for Shown<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

struct Counter {
    hits: Vec<u32>,
}

impl Deref for Counter {
    type Target = Vec<u32>;

    fn deref(&self) -> &Vec<u32> {
        &self.hits
    }
}

impl DerefMut for Counter {
    fn deref_mut(&mut self) -> &mut Vec<u32> {
        &mut self.hits
    }
}

fn first_of<T: Deref<Target = [u8]>>(value: &T) -> Option<u8> {
    value.first().copied()
}

fn doubled<T: Deref<Target = u8>>(value: Option<T>) -> Option<u8> {
    value.as_deref().map(|byte| byte * 2)
}

fn bump<T: DerefMut<Target = Vec<u32>>>(target: &mut T) -> usize {
    target.push(7);
    target.len()
}

fn zeroed<C: IndexMut<usize, Output = i32>>(values: &mut C, at: usize) {
    values[at] = 0;
}

fn narrowed<T: TryFrom<i64>>(value: i64) -> Result<T, T::Error> {
    T::try_from(value)
}

fn widened<T: TryInto<u8>>(value: T) -> Option<u8> {
    value.try_into().ok()
}

fn gathered<C: FromIterator<u8>>(count: u8) -> C {
    (1..=count).collect()
}

fn built<C: FromIterator<u8>>(values: Vec<u8>) -> C {
    C::from_iter(values)
}

fn optional<C: FromIterator<Option<u8>>>(values: Vec<Option<u8>>) -> C {
    values.into_iter().collect()
}

fn paired<C: FromIterator<(u8, char)>>() -> C {
    [(2, 'b'), (1, 'a'), (2, 'c')].into_iter().collect()
}

#[derive(Debug, Default)]
struct Tally {
    total: u32,
    seen: usize,
}

impl FromIterator<u8> for Tally {
    fn from_iter<I: IntoIterator<Item = u8>>(iterable: I) -> Self {
        let mut tally = Tally::default();
        for value in iterable {
            tally.total += u32::from(value);
            tally.seen += 1;
        }
        tally
    }
}

#[derive(Debug)]
struct Failure {
    code: u8,
    cause: Option<Box<Failure>>,
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "failure {}", self.code)
    }
}

impl Error for Failure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

fn chain<E: Error>(error: &E) -> Vec<String> {
    let mut messages = vec![error.to_string()];
    let mut current = error.source();
    while let Some(next) = current {
        messages.push(next.to_string());
        current = next.source();
    }
    messages
}

#[derive(Debug)]
struct Plain;

impl Display for Plain {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("plain")
    }
}

impl Error for Plain {}

fn depth(error: &dyn Error) -> usize {
    let mut depth = 0;
    let mut current = Some(error);
    while let Some(next) = current {
        depth += 1;
        current = next.source();
    }
    depth
}

pub fn main() {
    println!(
        "{:?} {:?}",
        first_of(&vec![4u8, 5]),
        first_of(&String::from("hi").into_bytes())
    );
    println!(
        "{:?} {:?}",
        doubled(Some(Box::new(4u8))),
        doubled(None::<Box<u8>>)
    );
    println!("{:?}", Some(Shown(3u8)).as_deref().copied());
    let mut counter = Counter { hits: vec![1, 2] };
    println!("{} {:?}", bump(&mut counter), counter.hits);
    let mut values = vec![1, 2, 3];
    zeroed(&mut values, 1);
    println!("{values:?}");
    println!(
        "{:?} {:?} {:?}",
        narrowed::<u8>(200),
        narrowed::<u8>(300).is_err(),
        narrowed::<i16>(-5)
    );
    println!("{:?} {:?}", widened(250u32), widened(-1i32));
    let listed: Vec<u8> = gathered(4);
    let ordered: BTreeSet<u8> = gathered(3);
    let mut hashed: Vec<u8> = gathered::<HashSet<u8>>(5).into_iter().collect();
    hashed.sort();
    let queued: VecDeque<u8> = built(vec![9, 8]);
    println!("{listed:?} {ordered:?} {hashed:?} {queued:?}");
    let whole: Option<Vec<u8>> = optional(vec![Some(1), Some(2)]);
    let broken: Option<BTreeSet<u8>> = optional(vec![Some(1), None]);
    println!("{whole:?} {broken:?}");
    let tally: Tally = gathered(4);
    let direct = Tally::from_iter(vec![5, 6]);
    let collected: Tally = vec![1u8, 1].into_iter().collect();
    let through: Tally = built(vec![3, 4, 5]);
    println!("{tally:?} {direct:?} {collected:?} {through:?}");
    let map: BTreeMap<u8, char> = paired();
    println!("{map:?}");
    let failure = Failure {
        code: 2,
        cause: Some(Box::new(Failure {
            code: 1,
            cause: None,
        })),
    };
    println!("{:?} {:?}", chain(&failure), chain(&Plain));
    println!("{:?}", failure.source().map(ToString::to_string));
    println!("{} {}", depth(&failure), depth(&Plain));
    let parsed = "x".parse::<u8>().unwrap_err();
    println!("{:?} {}", chain(&parsed), parsed.source().is_none());
    println!(
        "{:?} {:?}",
        chain(&Box::new(Plain)),
        chain(&Arc::new(&failure))
    );
    let boxed: Box<dyn Error> = Box::new(failure);
    println!("{} {}", depth(boxed.as_ref()), boxed.source().is_some());
    let text: Box<dyn Error> = "broken".into();
    println!("{} {}", depth(text.as_ref()), text.source().is_none());
}
