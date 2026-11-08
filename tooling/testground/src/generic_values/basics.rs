//! The basics of generic code: operator bounds at numbers and the crate's types, `impl Trait`
//! in argument and return, `dyn` references and boxes, and a trait's constants and constructors.

use std::fmt::{self, Debug, Display, Formatter};
use std::ops::{Add, AddAssign, Index, Mul, Neg};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, PartialOrd)]
struct Scalar(i32);

impl Debug for Scalar {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "S#{}", self.0)
    }
}

impl Neg for Scalar {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl AddAssign for Scalar {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl Add for Scalar {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Mul for Scalar {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self(self.0 * other.0)
    }
}

impl Display for Scalar {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Scalar({})", self.0)
    }
}

struct SourceA(i32);
struct SourceB(i32);

#[derive(Debug)]
struct Destination(i32);

impl From<SourceA> for Destination {
    fn from(source: SourceA) -> Self {
        Self(source.0 + 10)
    }
}

impl From<SourceB> for Destination {
    fn from(source: SourceB) -> Self {
        Self(source.0 + 20)
    }
}

fn generic_add<T: Add<Output = T>>(left: T, right: T) -> T {
    left + right
}

fn generic_multiply<T: Mul<Output = T>>(left: T, right: T) -> T {
    left * right
}

fn generic_larger<T: PartialOrd>(left: T, right: T) -> T {
    if left > right { left } else { right }
}

fn display_argument(value: impl Display) -> String {
    format!("display={value}")
}

fn display_return(value: i32) -> impl Display {
    Scalar(value)
}

trait Describe {
    fn name(&self) -> &'static str;

    fn description(&self) -> String {
        format!("description:{}", self.name())
    }
}

impl Describe for Scalar {
    fn name(&self) -> &'static str {
        "scalar"
    }
}

trait Factory: Sized {
    const LABEL: &'static str;

    fn new(value: i32) -> Self;
    fn value(&self) -> i32;
}

impl Factory for Scalar {
    const LABEL: &'static str = "scalar factory";

    fn new(value: i32) -> Self {
        Self(value)
    }

    fn value(&self) -> i32 {
        self.0
    }
}

fn construct<T: Factory>(value: i32) -> T {
    T::new(value)
}

fn factory_data<T: Factory>(value: T) -> (&'static str, i32) {
    (T::LABEL, value.value())
}

fn call_function(function: &dyn Fn(i32) -> i32, value: i32) -> i32 {
    function(value)
}

fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut largest = items[0];
    for item in &items[1..] {
        if *item > largest {
            largest = *item;
        }
    }
    largest
}

#[derive(Debug, Default)]
struct Holder<T> {
    value: T,
}

impl<T: Display> Holder<T> {
    fn describe(&self) -> String {
        format!("wrapped {}", self.value)
    }
}

struct Bag(Vec<i32>);

impl Index<usize> for Bag {
    type Output = i32;

    fn index(&self, index: usize) -> &i32 {
        &self.0[index]
    }
}

trait Valued {
    fn valued(&self) -> String;
}

impl Valued for i32 {
    fn valued(&self) -> String {
        format!("i32:{self}")
    }
}

impl Valued for u8 {
    fn valued(&self) -> String {
        format!("u8:{self}")
    }
}

fn valued<T>(value: T) -> String
where
    T: Valued,
{
    value.valued()
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Ranked {
    rank: i32,
    name: String,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Priority {
    Low,
    Medium,
    High,
}

fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |value| value + amount
}

pub(super) fn more_basics() {
    println!(
        "{} {} {:?} {:?}",
        largest(&[3, 1, 9, 2]),
        largest(&[1.5, 9.5, 3.0]),
        Scalar(3) * Scalar(4),
        -Scalar(5)
    );
    let mut scalar = Scalar(2);
    scalar += Scalar(6);
    let holder = Holder { value: 12 };
    println!(
        "{scalar:?} {} {:?} {}",
        holder.describe(),
        Holder::<i32>::default(),
        Bag(vec![4, 5, 6])[1]
    );
    println!(
        "{} {} {} {}",
        valued(-2i32),
        valued(255u8),
        Priority::Low < Priority::Medium,
        Priority::High > Priority::Medium
    );
    let mut ranked = vec![
        Ranked {
            rank: 2,
            name: "b".to_owned(),
        },
        Ranked {
            rank: 1,
            name: "a".to_owned(),
        },
        Ranked {
            rank: 2,
            name: "a".to_owned(),
        },
    ];
    ranked.sort();
    println!("{ranked:?}");
    let shapes: Vec<Box<dyn Describe>> = vec![Box::new(Scalar(3)), Box::new(Scalar(4))];
    for shape in shapes {
        println!("owned {}", shape.description());
    }
    println!("{} {}", make_adder(-2)(3), make_adder(10)(3));
}

pub(super) fn basics() {
    let scalar = Scalar(7);
    let from_a: Destination = SourceA(1).into();
    let from_b: Destination = SourceB(2).into();
    println!(
        "{scalar} {scalar:?} {from_a:?} {from_b:?} {:?}",
        (from_a.0, from_b.0)
    );
    println!(
        "{} {} {:?}",
        generic_add(2i32, 3),
        generic_add(1.5f64, 2.25),
        generic_add(Scalar(2), Scalar(3))
    );
    println!(
        "{} {} {:?}",
        generic_multiply(4i32, 5),
        generic_multiply(1.5f64, 2.0),
        generic_multiply(Scalar(4), Scalar(5))
    );
    println!(
        "{} {} {:?}",
        generic_larger(4i32, 5),
        generic_larger(4.5f64, 3.5),
        generic_larger(Scalar(4), Scalar(5))
    );
    let described: &dyn Describe = &scalar;
    let boxed: Box<dyn Describe> = Box::new(Scalar(10));
    println!(
        "{} {} {} {}",
        display_argument(Scalar(8)),
        display_return(9),
        described.description(),
        boxed.description()
    );
    let offset = 4;
    let closure = |value| value * 2 + offset;
    let made: Scalar = construct(11);
    println!("{} {:?}", call_function(&closure, 3), factory_data(made));
    let duration = Duration::from_secs(2) + Duration::from_millis(500);
    println!(
        "{:?}",
        (
            duration.as_secs(),
            duration.subsec_millis(),
            duration.as_millis()
        )
    );
}
