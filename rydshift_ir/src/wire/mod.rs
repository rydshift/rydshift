//! Compact binary `serde` codec for IR persistence and driver↔plugin IPC.
//!
//! Uses LEB128 varints (ZigZag for signed integers), raw IEEE-754 bytes for floats, positional
//! struct fields, and numeric enum variant indices — zero field/variant strings and zero external
//! dependencies.

mod de;
mod ser;

use std::fmt;

use serde::{Deserialize, Serialize};

/// Error returned by binary IR encoding or decoding.
#[derive(Debug, Clone)]
pub struct WireError(String);

impl WireError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for WireError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for WireError {}

impl serde::ser::Error for WireError {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self(message.to_string())
    }
}

impl serde::de::Error for WireError {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self(message.to_string())
    }
}

/// The stack left below which the codec grows the stack before it enters a nested value, and by
/// how much: a body of code a macro writes nests far deeper than the compiler thread's stack holds.
const RED_ZONE: usize = 100 * 1024;
const GROWN_BY: usize = 1024 * 1024;

/// How many levels of nesting the codec enters between two looks at the stack, whose frames the
/// red zone holds many times over: a leaf value, most of what is coded, is entered without one.
const LEVELS_BETWEEN_LOOKS: u32 = 8;

/// A codec that counts how deep it is in the value it codes.
trait Nesting {
    fn depth(&mut self) -> &mut u32;
}

/// Runs `enter`, which encodes or decodes a nested value with `codec`, on a stack grown where it
/// runs low, looked at every `LEVELS_BETWEEN_LOOKS` levels.
fn nested<Codec: Nesting, R>(codec: &mut Codec, enter: impl FnOnce(&mut Codec) -> R) -> R {
    let depth = codec.depth().wrapping_add(1);
    *codec.depth() = depth;
    let entered = if depth.is_multiple_of(LEVELS_BETWEEN_LOOKS) {
        stacker::maybe_grow(RED_ZONE, GROWN_BY, || enter(&mut *codec))
    } else {
        enter(&mut *codec)
    };
    *codec.depth() = depth.wrapping_sub(1);
    entered
}

/// Encodes `value` into a newly allocated byte buffer.
pub fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, WireError> {
    let mut out = Vec::new();
    to_buf(value, &mut out)?;
    Ok(out)
}

/// Appends the binary encoding of `value` into `out`.
pub fn to_buf<T: Serialize + ?Sized>(value: &T, out: &mut Vec<u8>) -> Result<(), WireError> {
    let mut serializer = ser::WireSerializer { out, depth: 0 };
    value.serialize(&mut serializer)
}

/// Decodes a value of `T` from the full byte slice `bytes`.
pub fn from_slice<'de, T: Deserialize<'de>>(bytes: &'de [u8]) -> Result<T, WireError> {
    let mut deserializer = de::WireDeserializer { bytes, depth: 0 };
    let value = T::deserialize(&mut deserializer)?;
    if !deserializer.bytes.is_empty() {
        return Err(WireError::new("trailing bytes in binary IR payload"));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::{from_slice, to_vec};

    #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
    enum Sample {
        Unit,
        Newtype(i64),
        Tuple(u128, f64, bool, char),
        Struct {
            name: String,
            items: Vec<i16>,
            opt: Option<u32>,
        },
    }

    /// A chain of boxes, as a body's nested expressions are, dropped a link at a time so that
    /// dropping it does not recurse as deep as it nests.
    #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
    struct Chain {
        depth: u32,
        inner: Option<Box<Chain>>,
    }

    impl Drop for Chain {
        fn drop(&mut self) {
            let mut next = self.inner.take();
            while let Some(mut link) = next {
                next = link.inner.take();
            }
        }
    }

    #[test]
    fn round_trips_values_nested_deeper_than_the_stack() {
        const DEPTH: u32 = 100_000;
        let run = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let mut chain = Chain {
                    depth: 0,
                    inner: None,
                };
                for depth in 1..=DEPTH {
                    chain = Chain {
                        depth,
                        inner: Some(Box::new(chain)),
                    };
                }
                let encoded = to_vec(&chain).ok();
                let decoded = encoded
                    .as_deref()
                    .and_then(|bytes| from_slice::<Chain>(bytes).ok());
                decoded.map(|decoded| decoded.depth)
            })
            .ok()
            .and_then(|thread| thread.join().ok())
            .flatten();
        assert_eq!(run, Some(DEPTH));
    }

    #[test]
    fn round_trips_primitives_and_enums() {
        let values = vec![
            Sample::Unit,
            Sample::Newtype(i64::MIN),
            Sample::Newtype(i64::MAX),
            Sample::Newtype(0),
            Sample::Newtype(-1),
            Sample::Tuple(u128::MAX, -0.0_f64, true, '🦀'),
            Sample::Struct {
                name: "rydshift".to_owned(),
                items: vec![i16::MIN, -1, 0, 1, 127, 128, i16::MAX],
                opt: Some(42),
            },
            Sample::Struct {
                name: String::new(),
                items: Vec::new(),
                opt: None,
            },
        ];
        let encoded = to_vec(&values).ok();
        let decoded = encoded
            .as_deref()
            .and_then(|bytes| from_slice::<Vec<Sample>>(bytes).ok());
        assert_eq!(decoded, Some(values));
    }
}
