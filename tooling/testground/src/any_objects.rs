//! Covers: fixtures::std_objects, fixtures::error_downcasts.
//! Objects of the standard library's traits: `dyn Iterator` chosen at run time, stepped, summed
//! and shared; one that owns what it gives, dropped part way; `dyn DoubleEndedIterator`
//! reversed; objects of auto traits alone; `dyn Any` told apart by type, downcast by reference,
//! mutably and by value, and through a trait of the crate's that hands itself as `Any`; and
//! `dyn Error` downcast the same ways, made in generic code, of text, by an upcast and inside an
//! `io::Error`, changed in place through it.

use std::any::{Any, TypeId};
use std::error::Error;
use std::{fmt, io};

use crate::kit::Loud;

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        (self.0 > 0).then(|| {
            self.0 -= 1;
            self.0 + 1
        })
    }
}

struct Bounds {
    low: u32,
    high: u32,
}

impl Iterator for Bounds {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        (self.low < self.high).then(|| {
            self.low += 1;
            self.low - 1
        })
    }
}

impl DoubleEndedIterator for Bounds {
    fn next_back(&mut self) -> Option<u32> {
        (self.low < self.high).then(|| {
            self.high -= 1;
            self.high
        })
    }
}

fn kept(loud: bool) -> Box<dyn Send + Sync> {
    if loud {
        Box::new(Loud("kept"))
    } else {
        Box::new(7u32)
    }
}

fn described(value: &dyn Any) -> String {
    if let Some(number) = value.downcast_ref::<u32>() {
        format!("u32 {number}")
    } else if let Some(text) = value.downcast_ref::<String>() {
        format!("text {text}")
    } else if value.is::<Countdown>() {
        String::from("a countdown")
    } else {
        String::from("something else")
    }
}

fn same<T: Any, U: Any>() -> bool {
    TypeId::of::<T>() == TypeId::of::<U>()
}

fn own_identity<T: Any>(value: &T) -> bool {
    value.type_id() == TypeId::of::<T>()
}

trait Component: Any {
    fn name(&self) -> String;

    fn as_any(&self) -> &dyn Any;
}

struct Health(u32);

impl Component for Health {
    fn name(&self) -> String {
        String::from("health")
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn chosen(even: bool) -> Box<dyn Iterator<Item = u32>> {
    if even {
        Box::new((0..6).filter(|value| value % 2 == 0))
    } else {
        Box::new(Countdown(3))
    }
}

fn total(items: &mut dyn Iterator<Item = u32>) -> u32 {
    items.sum()
}

fn iterators() {
    for even in [true, false] {
        println!("{:?}", chosen(even).collect::<Vec<u32>>());
    }
    let mut stepped: Box<dyn Iterator<Item = u32>> = Box::new(Countdown(4));
    println!(
        "{:?} {:?} {}",
        stepped.next(),
        stepped.next(),
        total(&mut *stepped)
    );
    let mut counted = Countdown(2);
    println!("{} {:?}", total(&mut counted), counted.next());
    let shared_range = 0_u32..3;
    let shared: &dyn Iterator<Item = u32> = &shared_range;
    let shared_countdown = Countdown(2);
    let shared_custom: &dyn Iterator<Item = u32> = &shared_countdown;
    println!(
        "shared {:?} {:?}",
        shared.size_hint(),
        shared_custom.size_hint()
    );
    let mut owning: Box<dyn Iterator<Item = Loud>> =
        Box::new(vec![Loud("first"), Loud("second"), Loud("third")].into_iter());
    if let Some(first) = owning.next() {
        println!("took {}", first.0);
    }
    drop(owning);
    let back: Box<dyn DoubleEndedIterator<Item = u32>> = Box::new(vec![1, 2, 3].into_iter());
    let spanned: Box<dyn DoubleEndedIterator<Item = u32>> = Box::new(Bounds { low: 0, high: 4 });
    println!(
        "{:?} {:?}",
        back.rev().collect::<Vec<_>>(),
        spanned.rev().collect::<Vec<_>>()
    );
    let held: Vec<Box<dyn Send + Sync>> = vec![kept(true), kept(false)];
    println!("holding {}", held.len());
    drop(held);
    let quiet: Box<dyn Send> = Box::new(String::from("quiet"));
    drop(quiet);
}

fn anys() {
    let values: Vec<Box<dyn Any>> = vec![
        Box::new(7u32),
        Box::new(String::from("seven")),
        Box::new(Countdown(1)),
        Box::new(1.5f64),
    ];
    for value in &values {
        println!("{}", described(value.as_ref()));
    }
    let mut counter: Box<dyn Any> = Box::new(41u32);
    if let Some(number) = counter.downcast_mut::<u32>() {
        *number += 1;
    }
    println!("{}", described(counter.as_ref()));
    match counter.downcast::<String>() {
        Ok(text) => println!("text {text}"),
        Err(other) => println!("not text: {}", described(other.as_ref())),
    }
    let text: Box<dyn Any> = Box::new(String::from("kept"));
    if let Ok(kept) = text.downcast::<String>() {
        println!("got {kept}");
    }
    println!(
        "{} {} {}",
        same::<u32, u32>(),
        same::<u32, i32>(),
        own_identity(&Health(3))
    );
    let components: Vec<Box<dyn Component>> = vec![Box::new(Health(10))];
    for component in &components {
        if let Some(health) = component.as_any().downcast_ref::<Health>() {
            println!("{} {}", component.name(), health.0);
        }
    }
    let sendable: Box<dyn Any + Send> = Box::new(5u8);
    println!(
        "{:?} {:?}",
        sendable.downcast_ref::<u8>(),
        sendable.downcast_ref::<u16>()
    );
}

#[derive(Debug)]
struct Refused(i32);

impl fmt::Display for Refused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "refused {}", self.0)
    }
}

impl Error for Refused {}

#[derive(Debug)]
struct Pair<T>(T, T);

impl<T: fmt::Debug> fmt::Display for Pair<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "pair {:?} {:?}", self.0, self.1)
    }
}

impl<T: fmt::Debug> Error for Pair<T> {}

trait Coded: Error {
    fn code(&self) -> i32;
}

impl Coded for Refused {
    fn code(&self) -> i32 {
        self.0
    }
}

fn erased<E: Error + Send + Sync + 'static>(error: E) -> Box<dyn Error + Send + Sync> {
    Box::new(error)
}

fn tested(label: &str, error: &(dyn Error + 'static)) {
    println!(
        "{label}: {:?} {} {} {}",
        error.downcast_ref::<Refused>().map(|refused| refused.0),
        error.is::<Pair<u16>>(),
        error.is::<Pair<u32>>(),
        error.is::<fmt::Error>()
    );
}

fn errors() {
    tested("boxed", &*erased(Refused(-1)));
    tested("generic", &*erased(Pair(1u16, 2)));
    let text: Box<dyn Error> = String::from("text").into();
    tested("text", &*text);
    let coded: Box<dyn Coded> = Box::new(Refused(3));
    println!("code {}", coded.code());
    let upcast: &dyn Error = &*coded;
    tested("upcast", upcast);
    let mut changed = erased(Refused(4));
    if let Some(refused) = changed.downcast_mut::<Refused>() {
        refused.0 = 40;
    }
    println!(
        "{changed} {}",
        changed.downcast_mut::<Pair<u16>>().is_none()
    );
    match erased(Pair(5u32, 6)).downcast::<Pair<u16>>() {
        Ok(pair) => println!("wrong {pair}"),
        Err(back) => println!(
            "back {:?}",
            back.downcast::<Pair<u32>>().map(|pair| pair.1).ok()
        ),
    }
    let mut io = io::Error::new(io::ErrorKind::InvalidData, Refused(7));
    if let Some(refused) = io
        .get_mut()
        .and_then(|inner| inner.downcast_mut::<Refused>())
    {
        refused.0 = 70;
    }
    println!(
        "io {:?}",
        io.into_inner()
            .and_then(|inner| inner.downcast::<Refused>().ok())
            .map(|refused| refused.0)
    );
}

pub fn main() {
    iterators();
    anys();
    errors();
}
