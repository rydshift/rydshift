//! Covers: fixtures::impl_selection.
//! Which impl a call reaches: default methods and their overrides with a trait constant,
//! blanket impls over every `Display`, impls that differ only in their trait arguments (`From`,
//! `PartialEq<Feet>`, `Render<T>`), impls for references, tuples, `Vec` and `Option` with an
//! overridden default, a derived `Clone` over fields with clones of their own, associated types
//! at a type argument, constructors through a trait, and inherent impls at a type argument taken
//! as function values.

use std::fmt;

trait Shape: fmt::Display {
    const SIDES: u32;

    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!(
            "{self} with {} sides and area {:.1}",
            Self::SIDES,
            self.area()
        )
    }
}

struct Square(f64);
struct Triangle(f64, f64);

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

struct Wrapper<T>(T);

impl<T: fmt::Display> fmt::Display for Wrapper<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<{}>", self.0)
    }
}

trait Describe {
    fn text(&self) -> String;
}

impl<T: fmt::Display> Describe for T {
    fn text(&self) -> String {
        format!("described {self}")
    }
}

#[derive(Debug, PartialEq)]
struct Meters(f64);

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

struct Feet(f64);

impl PartialEq<Feet> for Meters {
    fn eq(&self, other: &Feet) -> bool {
        let difference = self.0 - other.0 * 0.3048;
        difference < 0.001 && difference > -0.001
    }
}

fn convert<T, U: From<T>>(value: T) -> U {
    U::from(value)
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

trait Container {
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
        self.iter().map(Weight::weight).sum()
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

#[derive(Clone, Debug, Default, PartialEq)]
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
    let made: Vec<T> = (0..T::LIMIT).map(T::make).collect();
    let empty = T::default();
    let is_empty = |candidate: &T| *candidate == empty;
    format!(
        "{made:?} {}",
        made.iter().filter(|candidate| is_empty(candidate)).count()
    )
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
    println!("{} | {}", show(&Square(2.0)), show(&Triangle(3.0, 4.0)));
    println!(
        "{} {} {}",
        Wrapper(Wrapper(5)),
        Wrapper("text").text(),
        7.text()
    );
    let from_number: Meters = 3.into();
    let converted: Meters = convert(9);
    println!("{from_number:?} {:?} {converted:?}", Meters::from("four"));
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
    println!("{holder:?} {:?}", holder.clone());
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
    let parcel = Parcel(6);
    let twice_borrowed: &&Parcel = &&parcel;
    println!(
        "{} | {} | {}",
        weigh(&parcel),
        weigh(twice_borrowed),
        weigh(vec![Parcel(1), Parcel(4)])
    );
    println!(
        "{} | {} | {}",
        weigh(Some(Parcel(16))),
        weigh(None::<Parcel>),
        weigh((Some(&parcel), vec![Some(Parcel(5))]))
    );
    println!("{} {}", render_both(&Celsius(100)), make_all::<Token>());
    let take = Selected::<u8>::take;
    let add = Selected::<u8>::add;
    let length = Selected::<Vec<u8>>::length;
    let mut selected = Selected(4);
    println!(
        "selected {} {} {}",
        take(Selected(7)),
        add(&mut selected, 3),
        length(&Selected(vec![1, 2, 3]))
    );
}
