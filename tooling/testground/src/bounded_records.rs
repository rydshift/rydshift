//! Covers: fixtures::bound_records.
//! Bounds generic code is handed records for, as serde's derives and their dependents write them:
//! an impl whose where clause bounds a concrete type, which is proved where it is written; `Eq`
//! beside `Ord`, whose `PartialEq` both imply; a sealed marker trait that only bounds; a trait of
//! the program's whose standard supertrait brings `Display` and `Debug`; a `Hash` impl that hashes
//! a type with no glue through a bound; and a provided method whose own parameter has the name of
//! a parameter of the impl that inherits it; and an impl generic over two types, whose record
//! a call makes at types it names. An associated type bound by that trait of the program's, as
//! serde's `MapAccess::Error` is by `de::Error`; a `Hash` derive of a struct whose field's impl is
//! generic over its hasher; a trait whose supertrait of the program's has an associated type that
//! the impl's type fixes, as `num_traits`' `Num` does for `f64`; and a provided method that gives
//! a type of its own callable parameter, as nom's `map_res` does, called through a bound; and a
//! provided method bounded by its trait at its own associated type, as nom's `and_then` is, which
//! an impl's record writes as the default. And a blanket impl bounded by a trait whose supertrait
//! is the blanket impl's own, as rustls-pki-types' `PemObjectFilter` is, whose records hold each
//! other: called through the subtrait in generic code, and on the impl's type.

use std::collections::BTreeSet;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};

#[derive(Debug, Default)]
struct Config {
    depth: u8,
}

trait Visit {
    type Value;

    fn visit(&self) -> Self::Value;
}

/// What serde's derive writes for a container with `#[serde(default)]`.
struct ConfigVisitor;

impl Visit for ConfigVisitor
where
    Config: Default,
{
    type Value = Config;

    fn visit(&self) -> Config {
        Config::default()
    }
}

fn visited<V: Visit>(visitor: &V) -> V::Value {
    visitor.visit()
}

/// A set made of what generic code hands, bounded as `BTreeSet`'s `Deserialize` is.
fn ordered<T: Eq + Ord + Clone>(values: &[T]) -> BTreeSet<T> {
    values.iter().cloned().collect()
}

fn largest<T: Eq + Ord + Clone + fmt::Debug>(values: &[T]) -> Option<T> {
    let set = ordered(values);
    set.iter().next_back().cloned()
}

mod private {
    pub trait Sealed {}

    impl Sealed for u8 {}
    impl Sealed for &str {}
}

/// Sealed, and so implemented for no type outside this module's list.
trait Shown: private::Sealed + fmt::Display {}

impl Shown for u8 {}
impl Shown for &str {}

fn shown<T: Shown>(value: T) -> String {
    format!("<{value}>")
}

#[derive(Debug)]
struct Failure(&'static str);

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "failure: {}", self.0)
    }
}

impl std::error::Error for Failure {}

trait Reported: std::error::Error {
    fn code(&self) -> u8;
}

impl Reported for Failure {
    fn code(&self) -> u8 {
        7
    }
}

fn report<E: Reported>(error: &E) -> String {
    format!("{} ({:?}) code {}", error, error, error.code())
}

trait Access {
    type Error: Reported;

    fn failed(&self) -> Self::Error;
}

struct Source;

impl Access for Source {
    type Error = Failure;

    fn failed(&self) -> Failure {
        Failure("access")
    }
}

fn described<A: Access>(access: &A) -> String {
    let error = access.failed();
    format!("{error} {error:?} {}", error.code())
}

#[derive(PartialEq, Eq)]
struct Tagged<T> {
    tag: u8,
    value: T,
}

impl<T: Hash> Hash for Tagged<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.tag.hash(state);
        self.value.hash(state);
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Stamp(Tagged<u8>);

fn digest<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

trait Parse<I> {
    fn parse(&self, input: I) -> Option<I>;

    fn map_parsed<G, F: Fn(I) -> G>(&self, input: I, map: F) -> Option<G> {
        self.parse(input).map(map)
    }
}

/// Generic over a `G` of its own, as nom's `MapRes` is.
struct Skip<G>(G);

impl<G: Fn(u8) -> bool> Parse<u8> for Skip<G> {
    fn parse(&self, input: u8) -> Option<u8> {
        (self.0)(input).then_some(input)
    }
}

trait Convert<To> {
    fn convert(&self) -> To;
}

struct Wrapper<T>(T);

impl<Source: Copy, Target: From<Source>> Convert<Target> for Wrapper<Source> {
    fn convert(&self) -> Target {
        Target::from(self.0)
    }
}

fn converted<C: Convert<u64>>(value: &C) -> u64 {
    value.convert()
}

trait Num: Sized {
    type FromTextErr: fmt::Debug;

    fn from_text(text: &str) -> Result<Self, Self::FromTextErr>;
}

trait FloatCore: Num + Copy {}

trait Primitive: FloatCore {
    fn doubled(self) -> Self;
}

impl Num for f64 {
    type FromTextErr = std::num::ParseFloatError;

    fn from_text(text: &str) -> Result<f64, std::num::ParseFloatError> {
        text.parse()
    }
}

impl FloatCore for f64 {}

impl Primitive for f64 {
    fn doubled(self) -> f64 {
        self * 2.0
    }
}

fn parsed_doubled<P: Primitive>(text: &str) -> Result<P, P::FromTextErr> {
    P::from_text(text).map(Primitive::doubled)
}

/// What nom's `MapRes` is: a parser, and what maps what it gives.
struct MapRes<P, G> {
    parser: P,
    map: G,
}

trait Parser: Sized {
    fn parse_byte(&self, input: u8) -> Option<u8>;

    fn map_res<G: Fn(u8) -> Result<u8, String>>(self, map: G) -> MapRes<Self, G> {
        MapRes { parser: self, map }
    }
}

struct Digit;

impl Parser for Digit {
    fn parse_byte(&self, input: u8) -> Option<u8> {
        input.is_ascii_digit().then(|| input - b'0')
    }
}

fn mapped<P: Parser, G: Fn(u8) -> Result<u8, String>>(parser: P, map: G) -> MapRes<P, G> {
    parser.map_res(map)
}

impl<P: Parser, G: Fn(u8) -> Result<u8, String>> MapRes<P, G> {
    fn run(&self, input: u8) -> Option<Result<u8, String>> {
        self.parser.parse_byte(input).map(&self.map)
    }
}

trait Step<In> {
    type Out;

    fn step(&self, input: In) -> Self::Out;

    fn then<G: Step<Self::Out, Out = Next>, Next>(self, next: G) -> Chain<Self, G>
    where
        Self: Sized,
    {
        Chain(self, next)
    }
}

/// What nom's `AndThen` is: one step, then the next on what it gave.
struct Chain<A, B>(A, B);

impl<A, B> Chain<A, B> {
    fn run<In>(&self, input: In) -> B::Out
    where
        A: Step<In>,
        B: Step<A::Out>,
    {
        self.1.step(self.0.step(input))
    }
}

struct Double;

impl Step<u8> for Double {
    type Out = u16;

    fn step(&self, input: u8) -> u16 {
        u16::from(input) * 2
    }
}

struct Show;

impl Step<u16> for Show {
    type Out = String;

    fn step(&self, input: u16) -> String {
        format!("<{input}>")
    }
}

fn chained<S: Step<u8>, G: Step<S::Out, Out = String>>(first: S, next: G) -> String {
    first.then(next).run(3)
}

trait Section: Sized {
    fn from_section(kind: u8, body: Vec<u8>) -> Option<Self>;

    fn first(sections: &[(u8, Vec<u8>)]) -> Option<Self> {
        sections
            .iter()
            .find_map(|(kind, body)| Self::from_section(*kind, body.clone()))
    }
}

/// Bounded by the trait its blanket impl is of.
trait SectionFilter: Section + From<Vec<u8>> {
    const KIND: u8;
}

impl<T: SectionFilter + From<Vec<u8>>> Section for T {
    fn from_section(kind: u8, body: Vec<u8>) -> Option<T> {
        (T::KIND == kind).then(|| T::from(body))
    }
}

#[derive(Debug)]
struct Certificate(Vec<u8>);

impl SectionFilter for Certificate {
    const KIND: u8 = 2;
}

impl From<Vec<u8>> for Certificate {
    fn from(body: Vec<u8>) -> Certificate {
        Certificate(body)
    }
}

fn filtered<T: SectionFilter + fmt::Debug>(sections: &[(u8, Vec<u8>)]) -> String {
    format!("{} {:?}", T::KIND, T::first(sections))
}

pub fn main() {
    let sections = [(1, vec![9]), (2, vec![4, 5]), (2, vec![6])];
    println!(
        "{} {:?} {:?}",
        filtered::<Certificate>(&sections),
        Certificate::first(&sections[..1]),
        Certificate::from_section(2, vec![7]).map(|found| found.0)
    );
    println!("{} {}", chained(Double, Show), Double.then(Show).run(4));
    let config = visited(&ConfigVisitor);
    println!("{config:?} {}", config.depth);
    println!("{:?}", ordered(&[3, 1, 2, 1]));
    println!(
        "{:?}",
        largest(&["b".to_string(), "c".to_string(), "a".to_string()])
    );
    println!("{} {}", shown(5_u8), shown("text"));
    println!("{}", report(&Failure("disk")));
    println!("{}", described(&Source));
    let first = digest(&Tagged {
        tag: 1,
        value: 2_u8,
    });
    let second = digest(&Tagged {
        tag: 1,
        value: 2_u8,
    });
    let other = digest(&Tagged {
        tag: 1,
        value: "text",
    });
    println!("{} {}", first == second, first == other);
    let stamped = digest(&Stamp(Tagged {
        tag: 1,
        value: 2_u8,
    }));
    println!("{}", stamped == digest(&Stamp(Tagged { tag: 1, value: 3 })));
    println!(
        "{:?} {:?}",
        parsed_doubled::<f64>("1.5"),
        parsed_doubled::<f64>("one")
    );
    let halved = mapped(Digit, |digit| {
        if digit % 2 == 0 {
            Ok(digit / 2)
        } else {
            Err(format!("odd {digit}"))
        }
    });
    println!(
        "{:?} {:?} {:?}",
        halved.run(b'8'),
        halved.run(b'7'),
        halved.run(b'x')
    );
    let skip = Skip(|input: u8| input > 2);
    println!(
        "{} {} {}",
        converted(&Wrapper(7_u8)),
        <Wrapper<u16> as Convert<u32>>::convert(&Wrapper(9_u16)),
        Convert::<i64>::convert(&Wrapper(-3_i32))
    );
    println!(
        "{:?} {:?}",
        skip.map_parsed(3, u32::from),
        skip.map_parsed(1, u32::from)
    );
}
