//! Which impl a call reaches: default methods, supertraits, blanket impls, impls that differ only
//! in their trait arguments, impls for references, tuples and std types, and copies made through a
//! type parameter.

use std::fmt;

pub trait Shape: fmt::Display {
    const SIDES: u32;
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!(
            "{} with {} sides and area {:.1}",
            self,
            Self::SIDES,
            self.area()
        )
    }
}

pub struct Square(pub f64);
pub struct Triangle(pub f64, pub f64);

impl fmt::Display for Square {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "square {}", self.0)
    }
}

impl fmt::Display for Triangle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "triangle {}x{}", self.0, self.1)
    }
}

impl Shape for Square {
    const SIDES: u32 = 4;
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Triangle {
    const SIDES: u32 = 3;
    fn area(&self) -> f64 {
        self.0 * self.1 / 2.0
    }
    fn describe(&self) -> String {
        format!("a {self}")
    }
}

fn show<S: Shape>(shape: &S) -> String {
    format!("[{shape}] {}", shape.describe())
}

pub struct Wrapper<T>(pub T);

impl<T: fmt::Display> fmt::Display for Wrapper<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<{}>", self.0)
    }
}

pub trait Describe {
    fn text(&self) -> String;
}

impl<T: fmt::Display> Describe for T {
    fn text(&self) -> String {
        format!("described {self}")
    }
}

#[derive(Debug, PartialEq)]
pub struct Meters(pub f64);

impl From<i32> for Meters {
    fn from(value: i32) -> Self {
        Meters(f64::from(value))
    }
}

impl From<&str> for Meters {
    fn from(value: &str) -> Self {
        Meters(value.len() as f64)
    }
}

pub struct Feet(pub f64);

impl PartialEq<Feet> for Meters {
    fn eq(&self, other: &Feet) -> bool {
        let difference = self.0 - other.0 * 0.3048;
        difference < 0.001 && difference > -0.001
    }
}

#[derive(Debug)]
pub struct Counted(pub u32);

impl Clone for Counted {
    fn clone(&self) -> Self {
        Counted(self.0 + 1)
    }
}

#[derive(Clone, Debug)]
pub struct Holder<T> {
    pub first: Counted,
    pub second: T,
    pub rest: Vec<Counted>,
}

pub trait Container {
    type Item;
    fn first(&self) -> Self::Item;
}

pub struct Pair(pub i32, pub i32);

impl Container for Pair {
    type Item = i32;
    fn first(&self) -> i32 {
        self.0
    }
}

impl Container for Wrapper<&'static str> {
    type Item = String;
    fn first(&self) -> String {
        self.0.to_uppercase()
    }
}

fn first_twice<C: Container>(container: &C) -> (C::Item, C::Item) {
    (container.first(), container.first())
}

fn largest<T: PartialOrd + Copy>(values: &[T]) -> T {
    let mut best = values[0];
    for &value in values {
        if value > best {
            best = value;
        }
    }
    best
}

fn convert<T, U: From<T>>(value: T) -> U {
    U::from(value)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

fn twice<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

fn overwrite<T: Copy>(pair: (T, T), replacement: T) -> ((T, T), (T, T)) {
    let mut changed = pair;
    changed.0 = replacement;
    (pair, changed)
}

fn replace_first<T: Copy>(values: [T; 3], replacement: T) -> ([T; 3], [T; 3]) {
    let mut changed = values;
    changed[0] = replacement;
    (values, changed)
}

trait Weight {
    fn weight(&self) -> i32;

    fn doubled(&self) -> i32 {
        self.weight() * 2
    }
}

struct Parcel(i32);

impl Weight for Parcel {
    fn weight(&self) -> i32 {
        self.0
    }
}

impl<T: Weight> Weight for Vec<T> {
    fn weight(&self) -> i32 {
        let mut total = 0;
        for item in self {
            total += item.weight();
        }
        total
    }
}

impl<T: Weight> Weight for Option<T> {
    fn weight(&self) -> i32 {
        match self {
            Some(inner) => inner.weight(),
            None => 0,
        }
    }

    fn doubled(&self) -> i32 {
        self.weight() * 20
    }
}

impl<T: Weight> Weight for &T {
    fn weight(&self) -> i32 {
        (**self).weight() + 1
    }
}

impl<First: Weight, Second: Weight> Weight for (First, Second) {
    fn weight(&self) -> i32 {
        self.0.weight() + self.1.weight()
    }
}

fn weigh<T: Weight>(value: T) -> String {
    format!("{} {}", value.weight(), value.doubled())
}

trait Render<Target> {
    fn render(&self) -> Target;
}

struct Celsius(i32);

impl Render<i32> for Celsius {
    fn render(&self) -> i32 {
        self.0 * 9 / 5 + 32
    }
}

impl Render<String> for Celsius {
    fn render(&self) -> String {
        format!("{} C", self.0)
    }
}

fn render_both<T: Render<i32> + Render<String>>(value: &T) -> String {
    let number: i32 = value.render();
    let text: String = value.render();
    format!("{number} {text}")
}

trait Make {
    const LIMIT: i32;

    fn make(seed: i32) -> Self;
}

#[derive(Debug, Default, Clone, PartialEq)]
struct Token {
    id: i32,
}

impl Make for Token {
    const LIMIT: i32 = 3;

    fn make(seed: i32) -> Self {
        Token { id: seed * 10 }
    }
}

fn make_all<T: Make + Default + PartialEq + fmt::Debug>() -> String {
    let mut made = Vec::new();
    for seed in 0..T::LIMIT {
        made.push(T::make(seed));
    }
    let empty = T::default();
    let is_empty = |candidate: &T| *candidate == empty;
    let mut defaults = 0;
    for candidate in &made {
        if is_empty(candidate) {
            defaults += 1;
        }
    }
    format!("{made:?} {defaults}")
}

struct Selected<T>(T);

impl Selected<u8> {
    fn take(self) -> u8 {
        self.0
    }

    fn add(&mut self, amount: u8) -> u8 {
        self.0 += amount;
        self.0
    }
}

impl<T> Selected<Vec<T>> {
    fn length(&self) -> usize {
        self.0.len()
    }
}

pub fn main() {
    println!("{}", show(&Square(2.0)));
    println!("{}", show(&Triangle(3.0, 4.0)));
    println!("{}", Wrapper(Wrapper(5)));
    println!("{}", Wrapper("text").text());
    println!("{}", 7.text());

    let from_number: Meters = 3.into();
    let from_text = Meters::from("four");
    let converted: Meters = convert(9);
    println!("{from_number:?} {from_text:?} {converted:?}");
    println!(
        "{} {} {}",
        Meters(3.048) == Feet(10.0),
        Meters(1.0) == Feet(1.0),
        Meters(1.0) == Meters(1.0)
    );

    let holder = Holder {
        first: Counted(0),
        second: Counted(10),
        rest: vec![Counted(20), Counted(30)],
    };
    let copy = holder.clone();
    println!("{holder:?}");
    println!("{copy:?}");

    println!(
        "{:?} {:?}",
        first_twice(&Pair(4, 5)),
        first_twice(&Wrapper("ab"))
    );
    println!(
        "{} {:.1} {}",
        largest(&[3, 9, 4]),
        largest(&[1.5, 0.5]),
        largest(&['a', 'z', 'q'])
    );

    let origin = Point { x: 0, y: 0 };
    let mut points = twice(origin);
    points.0.x = 7;
    println!("{:?} {:?} {:?}", origin, points.0, points.1);
    let (before, after) = overwrite((1, 2), 9);
    println!("{before:?} {after:?}");
    let (before, after) = overwrite((origin, origin), Point { x: 1, y: 1 });
    println!("{before:?} {after:?}");
    let (before, after) = replace_first([origin; 3], Point { x: 2, y: 2 });
    println!("{before:?} {after:?}");
    let grid = [[origin; 2]; 2];
    let mut other = grid;
    other[0][0].x = 5;
    println!("{:?} {:?}", grid[0][0], other[0][0]);

    let parcel = Parcel(6);
    let twice_borrowed: &&Parcel = &&parcel;
    println!("{} | {}", weigh(&parcel), weigh(twice_borrowed));
    println!("{}", weigh(vec![Parcel(1), Parcel(4)]));
    println!("{} | {}", weigh(Some(Parcel(16))), weigh(None::<Parcel>));
    println!("{}", weigh((Some(&parcel), vec![Some(Parcel(5))])));
    println!("{}", render_both(&Celsius(100)));
    println!("{}", make_all::<Token>());

    let take = Selected::<u8>::take;
    println!("selected {}", take(Selected(7)));
    let add = Selected::<u8>::add;
    let mut selected = Selected(4);
    println!("selected {}", add(&mut selected, 3));
    let length = Selected::<Vec<u8>>::length;
    println!("selected {}", length(&Selected(vec![1, 2, 3])));
}
