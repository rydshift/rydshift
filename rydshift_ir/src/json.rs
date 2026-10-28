//! The IR as JSON, read as deep as it nests: each scope of a body holds what follows it, so a
//! body of many statements nests far deeper than serde_json's own limit. The depth is bounded by
//! the program the IR was resolved from, and by the stack of the thread that reads it.

use std::io::Read;

use serde::de::DeserializeOwned;

/// A value of `T` from all of `bytes`.
pub fn from_slice<T: DeserializeOwned>(bytes: &[u8]) -> serde_json::Result<T> {
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    deserializer.disable_recursion_limit();
    let value = T::deserialize(&mut deserializer)?;
    deserializer.end()?;
    Ok(value)
}

/// A value of `T` from all that `reader` reads.
pub fn from_reader<T: DeserializeOwned>(reader: impl Read) -> serde_json::Result<T> {
    let mut deserializer = serde_json::Deserializer::from_reader(reader);
    deserializer.disable_recursion_limit();
    let value = T::deserialize(&mut deserializer)?;
    deserializer.end()?;
    Ok(value)
}
