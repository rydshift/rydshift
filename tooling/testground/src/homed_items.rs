//! Covers: fixtures::module_homes.
//! Items one module writes and another reaches, as chrono's, serde_json's and try_from_expr's
//! modules do: an inherent impl written in another module than its type's, called from both;
//! a private type of another module that a public type holds and drops; and constants of trait
//! impls a macro writes, several to one module, read through a bound; a closure one module makes
//! and another calls; and an inherent method named `eq`, beside the type's `PartialEq`.

mod offsets {
    #[derive(Clone, Copy)]
    pub struct OffsetFormat {
        pub hours: i8,
    }

    pub fn written(format: OffsetFormat) -> String {
        format.format()
    }
}

mod formatting {
    use super::offsets::OffsetFormat;

    impl OffsetFormat {
        pub fn format(&self) -> String {
            format!("{:+03}:00", self.hours)
        }
    }

    pub fn formatted(hours: i8) -> String {
        OffsetFormat { hours }.format()
    }
}

mod errors {
    /// Holds a private type, as serde_json's `Error` holds its `ErrorImpl`.
    pub struct Error {
        inner: Box<ErrorImpl>,
    }

    struct ErrorImpl {
        line: usize,
    }

    impl Drop for ErrorImpl {
        fn drop(&mut self) {
            println!("drop error at line {}", self.line);
        }
    }

    impl Error {
        pub fn at(line: usize) -> Error {
            Error {
                inner: Box::new(ErrorImpl { line }),
            }
        }

        pub fn line(&self) -> usize {
            self.inner.line
        }
    }
}

mod scaling {
    pub fn scaler(factor: u32) -> impl Fn(u32) -> u32 {
        move |value| value * factor
    }
}

#[derive(PartialEq)]
struct Version(u8);

impl Version {
    /// Compares with a bare number, apart from the `PartialEq` of two versions.
    fn eq(&self, other: u8) -> bool {
        self.0 == other
    }
}

fn failed(line: usize) -> Result<u8, errors::Error> {
    Err(errors::Error::at(line))
}

trait Named {
    const NAMES: &'static [&'static str];
}

macro_rules! named {
    ($($ty:ty => [$($name:literal),*]),* $(,)?) => {
        $(impl Named for $ty {
            const NAMES: &'static [&'static str] = &[$($name),*];
        })*
    };
}

named! {
    u8 => ["byte"],
    u16 => ["short", "half"],
    String => [],
    bool => ["flag", "switch", "bit"],
}

fn names<T: Named>() -> String {
    T::NAMES.join("/")
}

pub fn main() {
    println!(
        "{} {}",
        offsets::written(offsets::OffsetFormat { hours: 5 }),
        formatting::formatted(-3)
    );
    match failed(12) {
        Ok(value) => println!("value {value}"),
        Err(error) => println!("failed at {}", error.line()),
    }
    let triple = scaling::scaler(3);
    println!(
        "{} {}",
        triple(4),
        [1, 2].map(scaling::scaler(5)).iter().sum::<u32>()
    );
    let version = Version(2);
    println!(
        "{} {} {}",
        version.eq(2),
        version == Version(2),
        PartialEq::eq(&version, &Version(3))
    );
    println!(
        "{} {} [{}] {}",
        names::<u8>(),
        names::<u16>(),
        names::<String>(),
        names::<bool>()
    );
}
