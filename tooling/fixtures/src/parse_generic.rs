//! Text parsed by `FromStr`: into a type parameter, through the record of its bound, and into
//! every standard type that parses, directly and through generic code.

use std::str::FromStr;

/// A type of the program's that parses itself.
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
    T::Err: std::fmt::Debug,
{
    match T::from_str(text) {
        Ok(_) => String::from("parsed"),
        Err(error) => format!("{error:?}"),
    }
}

pub fn main() {
    println!("{:?}", read::<i32>("42"));
    println!("{:?}", read::<u8>("300"));
    println!("{:?}", read::<f64>("2.5"));
    println!("{:?}", read::<bool>("true"));
    println!("{:?}", read::<char>("x"));
    println!("{:?}", read::<String>("text"));
    println!("{:?}", read::<Point>("1, 2"));
    println!("{:?}", read_all::<i64>(&["1", "2", "3"]));
    println!("{:?}", read_all::<i64>(&["1", "two"]));
    println!("{:?}", read_all::<Point>(&["1,2", "3"]));
    println!("{}", described::<bool>("yes"));
    println!("{}", described::<char>(""));
    println!("{}", described::<char>("ab"));
    println!("{}", described::<f32>("nope"));
    println!("{:?}", "true".parse::<bool>());
    println!("{:?}", "maybe".parse::<bool>());
    println!("{:?}", "é".parse::<char>());
    println!("{:?}", "words".parse::<String>());
    match "false".parse::<bool>() {
        Ok(value) => println!("{value}"),
        Err(error) => println!("{error}"),
    }
    if let Err(error) = "".parse::<char>() {
        println!("{error}");
    }
}
