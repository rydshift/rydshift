//! What a recorder of values hands a visitor, as `tracing` writes it: `self` of an impl for a value
//! held by value, `self` of an impl for `fmt::Arguments`, the field of a generic wrapper and the
//! wrapper itself, each made into a `&dyn Debug` and handed on through a `&mut dyn Visit`, to a
//! visitor that is a struct or a closure. Each object lies where the value it was made of does.

use std::fmt::{self, Debug, Display};
use std::ptr;

/// The name a value is recorded under.
struct Field {
    name: &'static str,
}

trait Visit {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug);
}

/// A closure is a visitor, which `dyn Value` writes itself through.
impl<F> Visit for F
where
    F: FnMut(&Field, &dyn Debug),
{
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        (self)(field, value);
    }
}

trait Value {
    fn record(&self, key: &Field, visitor: &mut dyn Visit);
}

impl Value for u64 {
    fn record(&self, key: &Field, visitor: &mut dyn Visit) {
        visitor.record_debug(key, self);
    }
}

impl Value for fmt::Arguments<'_> {
    fn record(&self, key: &Field, visitor: &mut dyn Visit) {
        visitor.record_debug(key, self);
    }
}

/// Records what it holds by its `Debug`.
struct DebugValue<T: Debug>(T);

impl<T: Debug> Value for DebugValue<T> {
    fn record(&self, key: &Field, visitor: &mut dyn Visit) {
        visitor.record_debug(key, &self.0);
    }
}

/// Records what it holds by its `Display`, through a `Debug` of its own.
struct DisplayValue<T: Display>(T);

impl<T: Display> Debug for DisplayValue<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}

impl<T: Display> Value for DisplayValue<T> {
    fn record(&self, key: &Field, visitor: &mut dyn Visit) {
        visitor.record_debug(key, self);
    }
}

impl<T: Value + ?Sized> Value for &T {
    fn record(&self, key: &Field, visitor: &mut dyn Visit) {
        (*self).record(key, visitor);
    }
}

impl<T: Value + ?Sized> Value for Box<T> {
    fn record(&self, key: &Field, visitor: &mut dyn Visit) {
        self.as_ref().record(key, visitor);
    }
}

impl Debug for dyn Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key = Field { name: "" };
        let mut written = Ok(());
        self.record(&key, &mut |_: &Field, value: &dyn Debug| {
            written = write!(formatter, "{value:?}");
        });
        written
    }
}

/// A record the wrappers hold.
#[derive(Debug)]
struct Pair {
    left: u32,
    right: u16,
}

/// What a visitor saw: each value as its `Debug` writes it, and where the object it was handed
/// lies.
#[derive(Default)]
struct Recorder {
    lines: Vec<String>,
    lying: Vec<usize>,
}

impl Visit for Recorder {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.lines.push(format!("{}={value:?}", field.name));
        self.lying.push(ptr::from_ref(value).cast::<()>().addr());
    }
}

fn recorded() {
    let count = 42u64;
    let pair = DebugValue(Pair { left: 1, right: 2 });
    let number = DebugValue(7u16);
    let shown = DisplayValue('x');
    let text = format_args!("plain");
    let borrowed: &u64 = &count;
    let boxed: Box<dyn Value> = Box::new(DebugValue(9i32));
    let mut recorder = Recorder::default();
    count.record(&Field { name: "count" }, &mut recorder);
    pair.record(&Field { name: "pair" }, &mut recorder);
    number.record(&Field { name: "number" }, &mut recorder);
    shown.record(&Field { name: "shown" }, &mut recorder);
    text.record(&Field { name: "text" }, &mut recorder);
    <&u64 as Value>::record(&borrowed, &Field { name: "borrowed" }, &mut recorder);
    boxed.record(&Field { name: "boxed" }, &mut recorder);
    println!("{}", recorder.lines.join(" "));
    let places = [
        ptr::from_ref(&count).addr(),
        ptr::from_ref(&pair.0).addr(),
        ptr::from_ref(&number.0).addr(),
        ptr::from_ref(&shown).addr(),
        ptr::from_ref(&text).addr(),
        ptr::from_ref(&count).addr(),
        ptr::from_ref(&*boxed).cast::<()>().addr(),
    ];
    let lies: Vec<bool> = places
        .iter()
        .zip(&recorder.lying)
        .map(|(place, lying)| place == lying)
        .collect();
    println!("lies {lies:?} {}", recorder.lying.len());
    println!(
        "pair {} {}",
        pair.0.left + u32::from(pair.0.right),
        number.0
    );
}

fn written() {
    let boxed: Box<dyn Value> = Box::new(DebugValue(Pair { left: 3, right: 4 }));
    let shown: Box<dyn Value> = Box::new(DisplayValue("shown"));
    let count: Box<dyn Value> = Box::new(5u64);
    println!("written {boxed:?} {shown:?} {count:?}");
}

pub fn main() {
    recorded();
    written();
}
