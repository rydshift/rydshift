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

/// Encodes `value` into a newly allocated byte buffer.
pub fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, WireError> {
    let mut out = Vec::new();
    to_buf(value, &mut out)?;
    Ok(out)
}

/// Appends the binary encoding of `value` into `out`.
pub fn to_buf<T: Serialize + ?Sized>(value: &T, out: &mut Vec<u8>) -> Result<(), WireError> {
    let mut serializer = ser::WireSerializer { out };
    value.serialize(&mut serializer)
}

/// Decodes a value of `T` from the full byte slice `bytes`.
pub fn from_slice<'de, T: Deserialize<'de>>(bytes: &'de [u8]) -> Result<T, WireError> {
    let mut deserializer = de::WireDeserializer { bytes };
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
