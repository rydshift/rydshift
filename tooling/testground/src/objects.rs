//! Covers: fixtures::trait_objects, fixtures::fat_pointers, fixtures::object_traits.
//! Trait objects: upcast through supertraits to `Named`, `Display` and `Debug`, boxed, counted,
//! pinned and borrowed mutably; shared through `Rc<RefCell<dyn _>>` with the concrete value
//! beside them; observers notified through a list of objects; an iterator supertrait upcast to
//! `dyn Iterator`; vtables of traits with an associated type and without a method generic of its
//! own; inherited object members; boxed errors and a boxed function pointer's impl.

use std::cell::RefCell;
use std::error::Error;
use std::fmt;
use std::pin::Pin;
use std::rc::Rc;

trait Named {
    fn name(&self) -> String;
}

trait Greeter: Named + fmt::Display + Unpin {
    fn greet(&self) -> String {
        format!("hello {}", self.name())
    }
}

struct Person(String);

impl Named for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

impl fmt::Display for Person {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "<{}>", self.0)
    }
}

impl Drop for Person {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Greeter for Person {}

fn show(named: &dyn Named) -> String {
    named.name()
}

fn display(value: &dyn fmt::Display) -> String {
    format!("{value}")
}

trait Counter: fmt::Debug {
    fn bump(&mut self) -> u32;
    fn total(&self) -> u32;
}

trait TracedCounter: Counter {}

#[derive(Debug)]
struct Steps {
    label: &'static str,
    count: u32,
}

impl Counter for Steps {
    fn bump(&mut self) -> u32 {
        self.count += 1;
        self.count
    }

    fn total(&self) -> u32 {
        self.count
    }
}

impl TracedCounter for Steps {}

impl Drop for Steps {
    fn drop(&mut self) {
        println!("drop steps {} at {}", self.label, self.count);
    }
}

fn generic_debug<Value: fmt::Debug + ?Sized>(value: &Value) -> String {
    format!("{value:?}")
}

trait Observer {
    fn seen(&self, value: i32);
}

struct Log(&'static str);

impl Observer for Log {
    fn seen(&self, value: i32) {
        println!("{} {value}", self.0);
    }
}

impl Drop for Log {
    fn drop(&mut self) {
        println!("drop log {}", self.0);
    }
}

fn notify(observers: &[Rc<dyn Observer>], value: i32) {
    for observer in observers {
        observer.seen(value);
    }
}

trait Source: Iterator<Item = u32> {
    fn source_name(&self) -> &'static str;
}

trait LayeredSource: Source {}

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let value = self.0;
        self.0 = self.0.saturating_sub(1);
        (value != 0).then_some(value)
    }
}

impl Source for Countdown {
    fn source_name(&self) -> &'static str {
        "countdown"
    }
}

impl LayeredSource for Countdown {}

trait Supply {
    type Item;

    fn get(&self) -> Self::Item;

    fn count(&self) -> usize {
        1
    }
}

struct One;

impl Supply for One {
    type Item = u8;

    fn get(&self) -> u8 {
        1
    }
}

struct Words(Vec<String>);

impl Supply for Words {
    type Item = String;

    fn get(&self) -> String {
        self.0.join(" ")
    }

    fn count(&self) -> usize {
        self.0.len()
    }
}

trait Shape {
    fn area(&self) -> u32;

    fn scaled<T: Into<u32>>(&self, by: T) -> u32
    where
        Self: Sized,
    {
        self.area() * by.into()
    }

    fn name(&self) -> String {
        String::from("shape")
    }
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

struct Circle(u32);

impl Shape for Circle {
    fn area(&self) -> u32 {
        3 * self.0 * self.0
    }

    fn name(&self) -> String {
        String::from("circle")
    }
}

fn generic_area<T: Shape + ?Sized>(shape: &T) -> u32 {
    shape.area()
}

trait Parent<Value> {
    type Answer;

    fn parent(&self, value: Value) -> Self::Answer;
}

trait Child: Parent<u32, Answer = String> {
    fn child(&self) -> &'static str;
}

struct Family;

impl Parent<u32> for Family {
    type Answer = String;

    fn parent(&self, value: u32) -> String {
        format!("parent {value}")
    }
}

impl Child for Family {
    fn child(&self) -> &'static str {
        "child"
    }
}

#[derive(Debug)]
struct Rejected(i32);

impl fmt::Display for Rejected {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "rejected {}", self.0)
    }
}

impl Error for Rejected {}

trait FunctionDescription {
    fn description(&self) -> &'static str;
}

impl FunctionDescription for fn() -> i32 {
    fn description(&self) -> &'static str {
        "function"
    }
}

fn answer() -> i32 {
    42
}

fn check(value: i32) -> Result<i32, Box<dyn Error>> {
    if value < 0 {
        return Err(Box::new(Rejected(value)));
    }
    if value == 0 {
        return Err("zero is not allowed".into());
    }
    let parsed: i32 = format!("{value}0").parse()?;
    Ok(parsed)
}

fn upcasts() {
    let greeter: Box<dyn Greeter> = Box::new(Person("ann".to_owned()));
    println!(
        "{} {} {greeter} {}",
        greeter.greet(),
        show(&*greeter),
        display(&*greeter)
    );
    let named: Box<dyn Named> = greeter;
    println!("upcast box {}", named.name());
    let counted: Rc<dyn Greeter> = Rc::new(Person("rc".to_owned()));
    let pinned = Pin::new(Rc::clone(&counted));
    let pinned_display: Pin<Rc<dyn fmt::Display>> = pinned;
    drop(pinned_display);
    let named = Rc::clone(&counted) as Rc<dyn Named>;
    let displayed: Rc<dyn fmt::Display> = counted;
    println!("upcast rc {} {displayed}", named.name());
    drop(named);
    let steps = Steps {
        label: "traced",
        count: 5,
    };
    let traced: &dyn TracedCounter = &steps;
    println!("transitive debug {}", generic_debug(traced));
    let mut countdown = Countdown(3);
    let layered: &mut dyn LayeredSource = &mut countdown;
    println!("{} {:?}", layered.source_name(), layered.next());
    let source: &mut dyn Source = layered;
    let iterator: &mut dyn Iterator<Item = u32> = source;
    println!("upcast iterator {:?}", iterator.next());
    let child: &dyn Child = &Family;
    let parent: &dyn Parent<u32, Answer = String> = child;
    println!("{} {} {}", child.child(), child.parent(7), parent.parent(8));
}

fn shared() {
    let concrete = Rc::new(RefCell::new(Steps {
        label: "walk",
        count: 0,
    }));
    let shared: Rc<RefCell<dyn Counter>> = concrete.clone();
    let again = Rc::clone(&shared);
    println!(
        "bump {} {}",
        shared.borrow_mut().bump(),
        again.borrow_mut().bump()
    );
    println!(
        "concrete sees {} with {} owners {:?}",
        concrete.borrow().count,
        Rc::strong_count(&concrete),
        shared.borrow()
    );
    drop(again);
    drop(concrete);
    println!(
        "owners left {} total {}",
        Rc::strong_count(&shared),
        shared.borrow().total()
    );
    drop(shared);
    let log = Rc::new(Log("log"));
    let mut observers: Vec<Rc<dyn Observer>> = vec![log.clone()];
    observers.push(Rc::new(Log("second")));
    notify(&observers, 7);
    println!("count {}", Rc::strong_count(&log));
    drop(observers);
    println!("count {}", Rc::strong_count(&log));
    let counters: Vec<Box<dyn Counter>> = vec![
        Box::new(Steps {
            label: "first",
            count: 1,
        }),
        Box::new(Steps {
            label: "second",
            count: 2,
        }),
    ];
    println!(
        "totals {:?}",
        counters
            .iter()
            .map(|counter| counter.total())
            .collect::<Vec<u32>>()
    );
    let mut borrowed = Steps {
        label: "borrowed upcast",
        count: 4,
    };
    let counter: &mut dyn Counter = &mut borrowed;
    let debug: &mut dyn fmt::Debug = counter;
    println!("mutable debug {debug:?}");
    let boxed: Box<dyn Counter> = Box::new(Steps {
        label: "upcast",
        count: 3,
    });
    let debug: Box<dyn fmt::Debug> = boxed;
    println!("boxed debug {debug:?}");
}

fn vtables() {
    let one: &dyn Supply<Item = u8> = &One;
    let words: Box<dyn Supply<Item = String>> =
        Box::new(Words(vec![String::from("a"), String::from("b")]));
    let sources: [Box<dyn Supply<Item = u8>>; 2] = [Box::new(One), Box::new(One)];
    println!(
        "{} {} {} {} {}",
        one.get(),
        one.count(),
        words.get(),
        words.count(),
        sources
            .iter()
            .map(|source| u32::from(source.get()))
            .sum::<u32>()
    );
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2)), Box::new(Circle(1))];
    for shape in &shapes {
        println!("{} {}", shape.name(), shape.area());
    }
    println!(
        "generic dyn {} scaled {}",
        generic_area(&*shapes[0]),
        Square(3).scaled(2u8)
    );
    for value in [4, 0, -3] {
        match check(value) {
            Ok(checked) => println!("check({value}) = {checked}"),
            Err(error) => println!("check({value}) failed: {error} / {error:?}"),
        }
    }
    let function: fn() -> i32 = answer;
    let described: Box<dyn FunctionDescription> = Box::new(function);
    println!("{} {}", described.description(), answer());
}

pub fn main() {
    upcasts();
    shared();
    vtables();
}
