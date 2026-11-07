//! `io::Error`: kinds, custom errors, their inner value and conversion through `?`.

use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
struct Root;

impl fmt::Display for Root {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("root")
    }
}

impl Error for Root {}

#[derive(Debug)]
struct Outer;

impl fmt::Display for Outer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("outer")
    }
}

impl Error for Outer {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&Root)
    }
}

fn kind_failure() -> Result<(), io::ErrorKind> {
    Err(io::ErrorKind::PermissionDenied)
}

fn converted() -> Result<(), io::Error> {
    kind_failure()?;
    Ok(())
}

pub fn main() {
    let kind: io::Error = io::ErrorKind::NotFound.into();
    println!(
        "kind {:?} {} {}",
        kind,
        kind,
        kind.kind() == io::ErrorKind::NotFound
    );

    let other = io::Error::other("plain");
    println!(
        "other {:?} {} {:?}",
        other,
        other,
        other.get_ref().map(ToString::to_string)
    );

    let custom = io::Error::new(io::ErrorKind::InvalidData, Outer);
    println!("custom {:?} {}", custom, custom);
    println!(
        "inner {:?} source {:?}",
        custom.get_ref().map(ToString::to_string),
        custom.source().map(ToString::to_string)
    );
    println!(
        "owned {:?}",
        custom.into_inner().map(|error| error.to_string())
    );

    match converted() {
        Ok(()) => println!("converted ok"),
        Err(error) => println!("converted {:?} {}", error.kind(), error),
    }
}
