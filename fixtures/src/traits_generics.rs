use std::fmt::{self, Debug, Display, Formatter};
use std::ops::{Add, AddAssign, Index, Mul, Neg};

pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut largest = items[0];
    for item in &items[1..] {
        if *item > largest {
            largest = *item;
        }
    }
    largest
}
pub fn add<T: Add<Output = T>>(left: T, right: T) -> T {
    left + right
}

#[derive(Clone, Copy, PartialEq)]
pub struct Scalar(pub i32);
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
impl Display for Scalar {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Scalar({})", self.0)
    }
}
impl Debug for Scalar {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "S#{}", self.0)
    }
}

pub trait Greeting {
    fn name(&self) -> &'static str;
    fn greet(&self) -> String {
        format!("hello {}", self.name())
    }
}
pub struct DefaultGreeter;
impl Greeting for DefaultGreeter {
    fn name(&self) -> &'static str {
        "default"
    }
}
pub struct LoudGreeter;
impl Greeting for LoudGreeter {
    fn name(&self) -> &'static str {
        "loud"
    }
    fn greet(&self) -> String {
        format!("HELLO {}", self.name())
    }
}

pub struct SourceA(pub i32);
pub struct SourceB(pub i32);
impl From<SourceA> for Scalar {
    fn from(source: SourceA) -> Self {
        Self(source.0)
    }
}
impl From<SourceB> for Scalar {
    fn from(source: SourceB) -> Self {
        Self(source.0 * 10)
    }
}

#[derive(Debug, Default)]
pub struct Wrapper<T> {
    pub value: T,
}
impl<T> Wrapper<T> {
    pub fn new(value: T) -> Self {
        Self { value }
    }
    pub fn get(&self) -> &T {
        &self.value
    }
}
impl<T: Display> Wrapper<T> {
    pub fn describe(&self) -> String {
        format!("wrapped {}", self.value)
    }
}

pub trait Shape {
    fn area(&self) -> i32;
}
pub struct Square(pub i32);
impl Shape for Square {
    fn area(&self) -> i32 {
        self.0 * self.0
    }
}
pub struct Rectangle(pub i32, pub i32);
impl Shape for Rectangle {
    fn area(&self) -> i32 {
        self.0 * self.1
    }
}

pub fn apply(function: &dyn Fn(i32) -> i32, value: i32) -> i32 {
    function(value)
}
pub fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |value| value + amount
}

pub trait Sequence {
    type Item;
    const START: i32;
    fn first(&self) -> Self::Item;
}
impl Sequence for Wrapper<i32> {
    type Item = i32;
    const START: i32 = 10;
    fn first(&self) -> i32 {
        self.value
    }
}

pub struct Bag(pub Vec<i32>);
impl Index<usize> for Bag {
    type Output = i32;
    fn index(&self, index: usize) -> &i32 {
        &self.0[index]
    }
}

pub trait Describe {
    fn describe_value(&self) -> String;
}
impl Describe for i32 {
    fn describe_value(&self) -> String {
        format!("i32:{self}")
    }
}
impl Describe for u8 {
    fn describe_value(&self) -> String {
        format!("u8:{self}")
    }
}
pub fn describe<T>(value: T) -> String
where
    T: Describe,
{
    value.describe_value()
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Ranked {
    pub rank: i32,
    pub name: String,
}
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Priority {
    Low,
    Medium,
    High,
}

pub fn main() {
    println!("largest ints = {:?}", largest(&[3, 1, 9, 2]));
    println!("largest floats = {:?}", largest(&[1.5, 9.5, 3.0]));
    println!("add int = {:?}", add(2i32, 3));
    println!("add float = {:?}", add(1.25f64, 2.5));
    println!("add scalar = {:?}", add(Scalar(2), Scalar(4)));
    println!("default greet = {:?}", DefaultGreeter.greet());
    println!("override greet = {:?}", LoudGreeter.greet());
    println!("display debug = {} {:?}", Scalar(7), Scalar(7));
    println!("from a = {:?}", Scalar::from(SourceA(3)));
    println!("from b = {:?}", Scalar::from(SourceB(3)));
    let wrapper = Wrapper::new(12);
    println!("wrapper get = {:?}", wrapper.get());
    println!("wrapper describe = {:?}", wrapper.describe());
    println!("wrapper default = {:?}", Wrapper::<i32>::default());
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(3)), Box::new(Rectangle(2, 5))];
    for shape in &shapes {
        println!("trait object area = {:?}", shape.area());
    }
    let double = |value| value * 2;
    println!("dyn fn = {:?}", apply(&double, 4));
    println!("impl fn = {:?}", make_adder(5)(7));
    println!(
        "associated = {:?} {:?}",
        Wrapper::<i32>::START,
        wrapper.first()
    );
    println!("mul neg = {:?} {:?}", Scalar(3) * Scalar(4), -Scalar(5));
    let mut scalar = Scalar(2);
    scalar += Scalar(6);
    println!("add assign = {:?}", scalar);
    println!("index = {:?}", Bag(vec![4, 5, 6])[1]);
    for value in [0i32, 7, -2] {
        println!("describe i32 = {:?}", describe(value));
    }
    for value in [0u8, 7, 255] {
        println!("describe u8 = {:?}", describe(value));
    }
    println!(
        "priority ordering = {:?} {:?}",
        Priority::Low < Priority::Medium,
        Priority::High > Priority::Medium
    );
    let mut ranked = vec![
        Ranked {
            rank: 2,
            name: "b".to_string(),
        },
        Ranked {
            rank: 1,
            name: "a".to_string(),
        },
        Ranked {
            rank: 2,
            name: "a".to_string(),
        },
    ];
    ranked.sort();
    for item in ranked {
        println!("ranked item = {:?}", item);
    }
    for shape in shapes {
        println!("owned trait object = {:?}", shape.area());
    }
    for amount in [0, 1, 10, -2] {
        println!("returned closure {amount} = {:?}", make_adder(amount)(3));
    }
    for pair in [
        (Scalar(1), Scalar(2)),
        (Scalar(-3), Scalar(3)),
        (Scalar(9), Scalar(0)),
    ] {
        println!("generic scalar add = {:?}", add(pair.0, pair.1));
    }
}
