use std::fmt::{self, Debug, Display, Formatter};
use std::ops::{Add, Mul};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
struct Scalar(i32);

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

fn generic_add<T>(left: T, right: T) -> T
where
    T: Add<Output = T>,
{
    left + right
}

fn generic_multiply<T>(left: T, right: T) -> T
where
    T: Mul<Output = T>,
{
    left * right
}

fn generic_larger<T>(left: T, right: T) -> T
where
    T: PartialOrd,
{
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

fn describe_ref(value: &dyn Describe) -> String {
    value.description()
}

fn describe_box(value: Box<dyn Describe>) -> String {
    value.description()
}

fn call_function(function: &dyn Fn(i32) -> i32, value: i32) -> i32 {
    function(value)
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

struct Calculator(i32);

impl Calculator {
    fn scale(&self, factor: i32) -> i32 {
        self.0 * factor
    }

    fn add_pair(&self, (left, right): (i32, i32)) -> i32 {
        self.0 + left + right
    }
}

#[derive(Debug)]
struct Wrapper<T> {
    value: T,
}

impl<T> Wrapper<T> {
    fn get_value(&self) -> &T {
        &self.value
    }
}

pub fn main() {
    let scalar = Scalar(7);
    println!("display = {}", scalar);
    println!("debug = {:?}", scalar);
    let from_a: Destination = SourceA(1).into();
    let from_b: Destination = SourceB(2).into();
    println!("two from impls = {:?} {:?}", from_a, from_b);
    println!("two from values = {:?}", (from_a.0, from_b.0));
    println!("generic add i32 = {:?}", generic_add(2i32, 3));
    println!("generic add f64 = {:?}", generic_add(1.5f64, 2.25));
    println!("generic add user = {:?}", generic_add(Scalar(2), Scalar(3)));
    println!("generic mul i32 = {:?}", generic_multiply(4i32, 5));
    println!("generic mul f64 = {:?}", generic_multiply(1.5f64, 2.0));
    println!(
        "generic mul user = {:?}",
        generic_multiply(Scalar(4), Scalar(5))
    );
    println!("generic larger i32 = {:?}", generic_larger(4i32, 5));
    println!("generic larger f64 = {:?}", generic_larger(4.5f64, 3.5));
    println!(
        "generic larger user = {:?}",
        generic_larger(Scalar(4), Scalar(5))
    );
    println!("impl trait argument = {:?}", display_argument(Scalar(8)));
    println!("impl trait return = {}", display_return(9));
    println!("dyn ref = {:?}", describe_ref(&scalar));
    println!("dyn box = {:?}", describe_box(Box::new(Scalar(10))));
    let offset = 4;
    let closure = |value| value * 2 + offset;
    println!("dyn fn = {:?}", call_function(&closure, 3));
    let made: Scalar = construct(11);
    println!("trait static and const = {:?}", factory_data(made));
    println!(
        "destructured method = {:?}",
        Calculator(10).add_pair((2, 3))
    );
    println!("typed method parameter = {:?}", Calculator(10).scale(3));
    let wrapped = Wrapper { value: Scalar(12) };
    println!("generic impl method = {:?}", wrapped.get_value());
    let duration = Duration::from_secs(2) + Duration::from_millis(500);
    println!(
        "duration = {:?}",
        (
            duration.as_secs(),
            duration.subsec_millis(),
            duration.as_millis()
        )
    );
}
