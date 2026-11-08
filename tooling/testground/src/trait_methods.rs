//! Covers: fixtures::counted_object_receivers, fixtures::held_conversions,
//! fixtures::trait_repeated_supertraits, fixtures::impl_names, fixtures::trait_self_bounds,
//! fixtures::parse_generic, fixtures::generic_trait_methods.
//! How a method is reached: a trait object's `self: Rc<Self>` and `self: Arc<Self>`; methods
//! generic over their own parameters, required and default, directly, through a bound and from
//! a default; a provided method bounded by its own trait; repeated routes to one supertrait;
//! impls beside functions named as generated code names impls, and impls of types declared in
//! function bodies; `FromStr` into a type parameter and every standard type; and the standard
//! `From` of a value as what holds it.

use std::cell::{Cell, RefCell};
use std::fmt::{Debug, Display};
use std::rc::Rc;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::task::Poll;

trait Receiver {
    fn area(&self) -> u32;
    fn consume(self: Rc<Self>) -> u32;
    fn shared(self: Arc<Self>) -> String;
}

struct Square {
    side: u32,
}

impl Drop for Square {
    fn drop(&mut self) {
        println!("drop square {}", self.side);
    }
}

impl Receiver for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }

    fn consume(self: Rc<Self>) -> u32 {
        println!("strong {}", Rc::strong_count(&self));
        self.side
    }

    fn shared(self: Arc<Self>) -> String {
        format!("arc {} {}", self.side, Arc::strong_count(&self))
    }
}

fn through<T: Receiver + ?Sized>(shape: Rc<T>) -> u32 {
    shape.consume() + 100
}

fn receivers() {
    let shape: Rc<dyn Receiver> = Rc::new(Square { side: 3 });
    let other = Rc::clone(&shape);
    println!("{} {}", shape.area(), shape.consume());
    println!("left {} {}", Rc::strong_count(&other), other.consume());
    let arc: Arc<dyn Receiver> = Arc::new(Square { side: 4 });
    let generic: Rc<dyn Receiver> = Rc::new(Square { side: 5 });
    println!("{} {}", arc.shared(), through(generic));
}

trait Describe {
    fn name(&self) -> String;

    fn describe<T: Display>(&self, detail: T) -> String;

    fn pick<T>(&self, first: T, second: T) -> T;

    fn twice<T: Display + Copy>(&self, detail: T) -> String {
        format!("{} / {}", self.describe(detail), self.describe(detail))
    }
}

struct Cat {
    lives: u8,
}

struct Robot;

impl Describe for Cat {
    fn name(&self) -> String {
        String::from("cat")
    }

    fn describe<T: Display>(&self, detail: T) -> String {
        format!("{} with {} lives: {detail}", self.name(), self.lives)
    }

    fn pick<T>(&self, first: T, second: T) -> T {
        if self.lives > 5 { first } else { second }
    }
}

impl Describe for Robot {
    fn name(&self) -> String {
        String::from("robot")
    }

    fn describe<T: Display>(&self, detail: T) -> String {
        format!("[{}] {detail}", self.name())
    }

    fn pick<T>(&self, _first: T, second: T) -> T {
        second
    }

    fn twice<T: Display + Copy>(&self, detail: T) -> String {
        format!("{detail}{detail}")
    }
}

fn show<D: Describe>(subject: &D, number: i64) -> String {
    format!("{} | {}", subject.describe(number), subject.twice('x'))
}

/// A trait whose provided methods are bounded by the trait itself.
trait Shape: Clone {
    fn area(&self) -> u32;
    fn name(&self) -> String;

    fn compare<Other: Shape>(&self, other: &Other) -> String {
        let order = if self.area() >= other.area() {
            ">="
        } else {
            "<"
        };
        format!("{} {order} {}", self.name(), other.name())
    }

    fn twice<Other: Shape>(&self, other: &Other) -> String {
        format!("{} / {}", other.compare(self), self.compare(other))
    }
}

#[derive(Clone)]
struct Tile(u32);

#[derive(Clone)]
struct Rectangle(u32, u32);

impl Shape for Tile {
    fn area(&self) -> u32 {
        self.0 * self.0
    }

    fn name(&self) -> String {
        format!("tile {}", self.0)
    }
}

impl Shape for Rectangle {
    fn area(&self) -> u32 {
        self.0 * self.1
    }

    fn name(&self) -> String {
        format!("rectangle {}x{}", self.0, self.1)
    }
}

struct Labelled<T>(T);

impl<T: Display> Labelled<T> {
    fn with<Other: Display>(&self, other: &Other) -> String {
        format!("{}: {other}", self.0)
    }
}

fn compared<First: Shape, Second: Shape>(first: &First, second: &Second) -> String {
    first.twice(second)
}

trait Parent {
    fn value(&self) -> u8;
}

#[expect(
    clippy::trait_duplication_in_bounds,
    reason = "the repeated bound is the case"
)]
trait Direct: Parent + Parent {}

#[expect(
    clippy::trait_duplication_in_bounds,
    reason = "the repeated bound is the case"
)]
trait Where
where
    Self: Parent + Parent,
{
}

trait Split: Parent
where
    Self: Parent,
{
}

impl Parent for Robot {
    fn value(&self) -> u8 {
        7
    }
}

impl Direct for Robot {}
impl Where for Robot {}
impl Split for Robot {}

fn through_parent<Value: Parent>(value: &Value) -> u8 {
    value.value()
}

fn direct<Value: Direct>(value: &Value) -> u8 {
    through_parent(value)
}

fn where_bound<Value: Where>(value: &Value) -> u8 {
    through_parent(value)
}

fn split<Value: Split>(value: &Value) -> u8 {
    through_parent(value)
}

fn dispatch() {
    let cat = Cat { lives: 9 };
    println!(
        "{} {} {} {}",
        cat.describe("purrs"),
        Robot.describe(42),
        cat.twice(1.5),
        Robot.twice("ab")
    );
    println!("{} {}", show(&cat, -3), show(&Robot, 7));
    println!(
        "{} {} {}",
        cat.pick("first", "second"),
        Robot.pick(1, 2),
        Cat { lives: 2 }.pick('a', 'b')
    );
    println!(
        "{} {}",
        Tile(3).compare(&Rectangle(2, 4)),
        compared(&Rectangle(1, 1), &Tile(2))
    );
    println!(
        "{} {}",
        compared(&Tile(5), &Tile(5)),
        Labelled("area").with(&Tile(4).area())
    );
    println!(
        "{} {} {}",
        direct(&Robot),
        where_bound(&Robot),
        split(&Robot)
    );
}

trait Spoken {
    fn spoken(&self) -> String;
}

fn impl0() -> u32 {
    10
}

impl Spoken for Tile {
    fn spoken(&self) -> String {
        format!("tile {}", self.0)
    }
}

impl Spoken for u8 {
    fn spoken(&self) -> String {
        format!("byte {self}")
    }
}

fn impl1() -> u32 {
    11
}

fn left() -> String {
    struct Held;
    impl Spoken for Held {
        fn spoken(&self) -> String {
            String::from("left")
        }
    }
    Held.spoken()
}

fn right() -> String {
    struct Held;
    impl Spoken for Held {
        fn spoken(&self) -> String {
            String::from("right")
        }
    }
    Held.spoken()
}

fn all_spoken<T: Spoken>(items: &[T]) -> Vec<String> {
    items.iter().map(Spoken::spoken).collect()
}

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl FromStr for Point {
    type Err = String;

    fn from_str(text: &str) -> Result<Point, String> {
        let (x, y) = text
            .split_once(',')
            .ok_or_else(|| format!("no comma in {text:?}"))?;
        let x = x.trim().parse::<i32>().map_err(|error| error.to_string())?;
        let y = y.trim().parse::<i32>().map_err(|error| error.to_string())?;
        Ok(Point { x, y })
    }
}

fn read<T: FromStr>(text: &str) -> Option<T> {
    text.parse::<T>().ok()
}

fn read_all<T: FromStr>(texts: &[&str]) -> Result<Vec<T>, T::Err> {
    texts.iter().map(|text| text.parse::<T>()).collect()
}

fn described<T: FromStr>(text: &str) -> String
where
    T::Err: Debug,
{
    match T::from_str(text) {
        Ok(_) => String::from("parsed"),
        Err(error) => format!("{error:?}"),
    }
}

fn names_and_parsing() {
    println!(
        "{} {} {} {}",
        impl0(),
        impl1(),
        Tile(1).spoken(),
        2u8.spoken()
    );
    println!(
        "{:?} {:?} {} {}",
        all_spoken(&[Tile(3), Tile(4)]),
        all_spoken(&[5u8]),
        left(),
        right()
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        read::<i32>("42"),
        read::<u8>("300"),
        read::<f64>("2.5"),
        read::<bool>("true")
    );
    println!(
        "{:?} {:?} {:?}",
        read::<char>("x"),
        read::<String>("text"),
        read::<Point>("1, 2")
    );
    println!(
        "{:?} {:?} {:?}",
        read_all::<i64>(&["1", "2", "3"]),
        read_all::<i64>(&["1", "two"]),
        read_all::<Point>(&["1,2", "3"])
    );
    println!(
        "{} {} {} {}",
        described::<bool>("yes"),
        described::<char>(""),
        described::<char>("ab"),
        described::<f32>("nope")
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        "true".parse::<bool>(),
        "maybe".parse::<bool>(),
        "é".parse::<char>(),
        "words".parse::<String>()
    );
    match "false".parse::<bool>() {
        Ok(value) => println!("{value}"),
        Err(error) => println!("{error}"),
    }
    if let Err(error) = "".parse::<char>() {
        println!("{error}");
    }
}

#[expect(
    clippy::useless_conversion,
    reason = "the standard library's `From<T> for T`"
)]
fn same<T: From<T>>(value: T) -> T {
    T::from(value)
}

fn conversions() {
    let boxed: Box<Point> = Box::from(Point { x: 1, y: 0 });
    let shared: Rc<Point> = Rc::from(Point { x: 2, y: 0 });
    let atomic_shared: Arc<String> = Arc::from(String::from("arc"));
    println!("{boxed:?} {shared:?} {atomic_shared}");
    let cell: Cell<i32> = Cell::from(3);
    let refcell: RefCell<Vec<i32>> = RefCell::from(vec![4]);
    let lock: Mutex<i32> = Mutex::from(5);
    let read_write: RwLock<i32> = RwLock::from(6);
    let counter: AtomicU64 = AtomicU64::from(7);
    println!(
        "{} {:?} {:?} {:?} {}",
        cell.get(),
        refcell.borrow(),
        lock.lock().map(|guard| *guard),
        read_write.read().map(|guard| *guard),
        counter.load(Ordering::Relaxed)
    );
    let optional: Option<Point> = Option::from(Point { x: 8, y: 0 });
    let nested: Option<Option<i32>> = Some(9).into();
    let polled: Poll<i32> = Poll::from(10);
    println!(
        "{optional:?} {nested:?} {polled:?} {:?} {}",
        same(Point { x: 11, y: 0 }),
        same(String::from("same"))
    );
    let text: Box<str> = Box::from("boxed text");
    let from_vector: Box<[i32]> = Box::from(vec![12, 13]);
    let from_array: Box<[i32]> = Box::from([14, 15]);
    println!("{text} {from_vector:?} {from_array:?}");
    println!(
        "{:?} {:?} {}",
        Vec::from(from_vector),
        Vec::from(String::from("hi")),
        String::from(text)
    );
}

pub fn main() {
    receivers();
    dispatch();
    names_and_parsing();
    conversions();
}
