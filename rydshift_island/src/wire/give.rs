//! What the island gives back by value: what a function gives back, and what it was lent to
//! change, written as `Encode` writes it, but moved. A value that holds nothing that moves is
//! written as it encodes; one that holds an `io::Error` keeps the error's payload in the island,
//! and one that holds a `FromUtf8Error` gives up its bytes. A container gives what it holds the
//! same way, so what holds such a value at any depth is given as the value is.

use crate::__rydshift_extern_std::borrow::Cow;
use crate::__rydshift_extern_std::collections::{BTreeMap, BTreeSet};
use crate::__rydshift_extern_std::ops::Range;
use crate::__rydshift_extern_std::{borrow::ToOwned, boxed::Box, string::String, vec::Vec};

use super::{Encode, TooLong, encode_length, encode_vector_layout};

/// A value a function gives back or was lent to change, written by value.
pub trait Give {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong>;
}

/// What holds nothing that moves is given as it encodes.
macro_rules! given_as_encoded {
    ($($value:ty),*) => {$(
        impl Give for $value {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                self.encode(output)
            }
        }
    )*};
}

given_as_encoded!(
    bool,
    char,
    (),
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    f32,
    f64,
    String,
    Box<str>,
    std::io::ErrorKind,
    std::fmt::Error,
    std::cmp::Ordering,
    std::process::ExitCode,
    std::time::Duration,
    std::net::IpAddr,
    std::net::Ipv4Addr,
    std::net::Ipv6Addr,
    std::net::SocketAddr,
    std::net::SocketAddrV4,
    std::net::SocketAddrV6
);

#[cfg(any(unix, target_os = "wasi"))]
given_as_encoded!(std::ffi::OsString, std::path::PathBuf);

/// A marker holds no value of the type it names: no bytes.
impl<Marked: ?Sized> Give for std::marker::PhantomData<Marked> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }
}

/// A borrow is written as what it borrows, which stays where it is.
impl<Value: Encode + ?Sized> Give for &Value {
    // The reference's own encode, which shows what it refers to: `self.encode` is the value's.
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        <&Value as Encode>::encode(&self, output)
    }
}

impl<Value: Encode + ?Sized> Give for &mut Value {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }
}

impl<Borrowed: Encode + ToOwned + ?Sized> Give for Cow<'_, Borrowed>
where
    Borrowed::Owned: Encode,
{
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }
}

/// An ordered set's elements are compared by the standard library alone, so none moves.
impl<Element: Encode> Give for BTreeSet<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }
}

impl<Value: Give> Give for Box<Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        (*self).give(output)
    }
}

/// A boxed slice is its elements, as a slice is, with no room beyond them.
impl<Element: Give> Give for Box<[Element]> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.len(), output)?;
        self.into_vec()
            .into_iter()
            .try_for_each(|element| element.give(output))
    }
}

impl<Element: Give> Give for Vec<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let capacity = self.capacity();
        encode_length(self.len(), output)?;
        self.into_iter()
            .try_for_each(|element| element.give(output))?;
        encode_vector_layout::<Element>(capacity, output)
    }
}

impl<Element: Give, const LENGTH: usize> Give for [Element; LENGTH] {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        // By value in every edition, as the method is from 2021's on alone.
        IntoIterator::into_iter(self).try_for_each(|element| element.give(output))
    }
}

impl<Value: Give> Give for Option<Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            None => 0_u8.encode(output),
            Some(value) => {
                1_u8.encode(output)?;
                value.give(output)
            }
        }
    }
}

impl<Value: Give, Failure: Give> Give for Result<Value, Failure> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            Ok(value) => {
                0_u8.encode(output)?;
                value.give(output)
            }
            Err(failure) => {
                1_u8.encode(output)?;
                failure.give(output)
            }
        }
    }
}

impl<Broken: Give, Continued: Give> Give for std::ops::ControlFlow<Broken, Continued> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            std::ops::ControlFlow::Continue(value) => {
                0_u8.encode(output)?;
                value.give(output)
            }
            std::ops::ControlFlow::Break(value) => {
                1_u8.encode(output)?;
                value.give(output)
            }
        }
    }
}

impl<Index: Give> Give for Range<Index> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.start.give(output)?;
        self.end.give(output)
    }
}

/// An ordered map's keys are compared by the standard library alone, so only its values move.
impl<Key: Encode, Value: Give> Give for BTreeMap<Key, Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.len(), output)?;
        self.into_iter().try_for_each(|(key, value)| {
            key.encode(output)?;
            value.give(output)
        })
    }
}

macro_rules! tuples {
    ($(($($field:ident $name:ident),+))*) => {$(
        impl<$($field: Give),+> Give for ($($field,)+) {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                let ($($name,)+) = self;
                $($name.give(output)?;)+
                Ok(())
            }
        }
    )*};
}

tuples! {
    (First first)
    (First first, Second second)
    (First first, Second second, Third third)
    (First first, Second second, Third third, Fourth fourth)
    (First first, Second second, Third third, Fourth fourth, Fifth fifth)
    (First first, Second second, Third third, Fourth fourth, Fifth fifth, Sixth sixth)
    (First first, Second second, Third third, Fourth fourth, Fifth fifth, Sixth sixth, Seventh seventh)
    (First first, Second second, Third third, Fourth fourth, Fifth fifth, Sixth sixth, Seventh seventh, Eighth eighth)
}
