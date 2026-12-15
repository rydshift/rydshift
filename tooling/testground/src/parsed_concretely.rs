//! Covers: fixtures::concrete_parses.
//! Traits and functions whose own bounds are of concrete standard types: `u8: TryFrom<Self>`,
//! `u32: FromStr`, `String: FromStr`, and the error each impl gives, named, returned, shown and
//! compared, with the bound on a trait, a method, an impl and a function.

use std::fmt::{Debug, Display};
use std::net::IpAddr;
use std::num::{ParseFloatError, ParseIntError};
use std::str::FromStr;

trait Narrow: Sized + Copy
where
    u8: TryFrom<Self>,
{
    fn narrow(self) -> Result<u8, <u8 as TryFrom<Self>>::Error> {
        u8::try_from(self)
    }

    fn narrowed_or(self, other: u8) -> u8 {
        self.narrow().unwrap_or(other)
    }
}

impl Narrow for u32 {}
impl Narrow for i64 {}
impl Narrow for char {}
impl Narrow for u8 {}

trait Reads
where
    u32: FromStr<Err = ParseIntError>,
    f64: FromStr,
    String: FromStr,
    <f64 as FromStr>::Err: Debug,
{
    fn text(&self) -> &str;

    fn number(&self) -> Result<u32, <u32 as FromStr>::Err> {
        self.text().parse()
    }

    fn real(&self) -> Result<f64, <f64 as FromStr>::Err> {
        self.text().parse()
    }

    fn owned(&self) -> Result<String, <String as FromStr>::Err> {
        self.text().parse()
    }
}

impl Reads for str {
    fn text(&self) -> &str {
        self
    }
}

struct Line(String);

impl Reads for Line {
    fn text(&self) -> &str {
        &self.0
    }
}

fn narrowed<Wide: Narrow>(wide: Wide) -> Option<String>
where
    u8: TryFrom<Wide, Error: Display>,
{
    wide.narrow().err().map(|error| error.to_string())
}

fn converted<From>(from: From) -> Result<i16, <i16 as TryFrom<From>>::Error>
where
    i16: TryFrom<From>,
{
    i16::try_from(from)
}

fn parsed<Thing>(text: &str) -> Result<Thing, String>
where
    Thing: FromStr<Err: Debug>,
    bool: FromStr,
{
    let flag = <bool as FromStr>::from_str("true").is_ok();
    text.parse::<Thing>()
        .map_err(|error| format!("{error:?} {flag}"))
}

fn error_of(real: Result<f64, ParseFloatError>) -> String {
    real.map_or_else(|error| error.to_string(), |value| value.to_string())
}

pub fn main() {
    println!("{:?} {:?}", 200_u32.narrow(), 300_u32.narrow());
    println!("{:?} {}", (-1_i64).narrow(), (-1_i64).narrowed_or(9));
    println!("{:?} {:?}", 'a'.narrow(), '\u{3b1}'.narrow());
    println!("{:?}", 7_u8.narrow());
    println!("{:?} {:?}", narrowed(256_u32), narrowed('\u{3b1}'));
    println!("{:?} {:?}", converted(40_000_u16), converted(-5_i8));
    println!("{:?} {:?}", "12".number(), "x".number());
    println!("{} {}", error_of("1.5".real()), error_of("y".real()));
    println!("{:?}", Line("kept".to_owned()).owned());
    println!(
        "{:?}",
        Line("77".to_owned()).number().map(|value| value + 1)
    );
    println!("{:?} {:?}", parsed::<char>("ab"), parsed::<u8>("5"));
    println!("{:?}", parsed::<IpAddr>("::1"));
}
