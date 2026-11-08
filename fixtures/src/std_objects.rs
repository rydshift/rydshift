//! Trait objects of the standard library's traits.

use std::any::{Any, TypeId};

/// Counts down from where it starts, to one.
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

/// The numbers from `low` up to `high`, from either end.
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

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// A value only dropped, whatever it is: an object of auto traits alone.
fn kept(loud: bool) -> Box<dyn Send + Sync> {
    if loud {
        Box::new(Loud("kept"))
    } else {
        Box::new(7u32)
    }
}

/// What a value of a type nothing names is, told apart by its type.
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

/// A part of something, which can be told apart by its type.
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

pub fn main() {
    for even in [true, false] {
        let items: Vec<u32> = chosen(even).collect();
        println!("{items:?}");
    }
    let mut stepped: Box<dyn Iterator<Item = u32>> = Box::new(Countdown(4));
    println!("{:?} {:?}", stepped.next(), stepped.next());
    println!("{}", total(&mut *stepped));
    let mut counted = Countdown(2);
    println!("{} {:?}", total(&mut counted), counted.next());

    let shared_range = 0_u32..3;
    let shared: &dyn Iterator<Item = u32> = &shared_range;
    println!("shared {:?}", shared.size_hint());
    let shared_countdown = Countdown(2);
    let shared_custom: &dyn Iterator<Item = u32> = &shared_countdown;
    println!("shared custom {:?}", shared_custom.size_hint());

    let mut owning: Box<dyn Iterator<Item = Loud>> =
        Box::new(vec![Loud("first"), Loud("second"), Loud("third")].into_iter());
    if let Some(first) = owning.next() {
        println!("took {}", first.0);
    }
    drop(owning);
    println!("dropped");

    let back: Box<dyn DoubleEndedIterator<Item = u32>> = Box::new(vec![1, 2, 3].into_iter());
    println!("{:?}", back.rev().collect::<Vec<_>>());
    let spanned: Box<dyn DoubleEndedIterator<Item = u32>> = Box::new(Bounds { low: 0, high: 4 });
    println!("{:?}", spanned.rev().collect::<Vec<_>>());

    let held: Vec<Box<dyn Send + Sync>> = vec![kept(true), kept(false)];
    println!("holding {}", held.len());
    drop(held);
    let quiet: Box<dyn Send> = Box::new(String::from("quiet"));
    drop(quiet);
    println!("released");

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
