//! Text of the operating system and paths, on the Unix and WASI an island is compiled for, where
//! both are bytes that need not be UTF-8. A borrowed one, `&OsStr` or `&Path`, is its bytes as a
//! slice is; an owned one, `OsString` or `PathBuf`, is them as a `Vec<u8>` is, with its capacity
//! and the layout of a byte.

use crate::__rydshift_extern_std::ffi::{OsStr, OsString};
use crate::__rydshift_extern_std::path::{Path, PathBuf};
use crate::__rydshift_extern_std::{convert::TryFrom, vec::Vec};

// An island of WASI's target has unix's extensions too, and a crate in it may be told it is unix.
#[cfg(any(unix, target_os = "wasi"))]
use crate::__rydshift_extern_std::os::unix::ffi::OsStringExt;

use super::input::RunLength;
use super::lend::{Held, Lent};
use super::{Decode, Encode, Input, Malformed, TooLong, encode_length};

impl Encode for OsStr {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let bytes = self.as_encoded_bytes();
        encode_length(bytes.len(), output)?;
        output.extend_from_slice(bytes);
        Ok(())
    }
}

impl Encode for Path {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.as_os_str().encode(output)
    }
}

impl Encode for OsString {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.as_os_str().encode(output)?;
        u64::try_from(self.capacity())
            .map_err(|_| TooLong(self.capacity()))?
            .encode(output)?;
        // The layout of the bytes it holds, as a vector of them writes it.
        1_u64.encode(output)?;
        1_u64.encode(output)
    }
}

impl Encode for PathBuf {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        // A `PathBuf` is its `OsString`, whose capacity is the path's.
        let text: &OsStr = self.as_os_str();
        text.encode(output)?;
        u64::try_from(self.capacity())
            .map_err(|_| TooLong(self.capacity()))?
            .encode(output)?;
        1_u64.encode(output)?;
        1_u64.encode(output)
    }
}

impl Decode for OsString {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(OsString::from_vec(Vec::<u8>::decode(input)?))
    }
}

impl Decode for PathBuf {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(PathBuf::from(OsString::decode(input)?))
    }
}

/// The bytes held for a borrowed `OsStr` or `Path`, whose wire form has no owned capacity.
pub struct LentOsString(OsString);

impl LentOsString {
    fn read(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let RunLength { length, .. } = input.run_length()?;
        Ok(LentOsString(OsString::from_vec(
            input.take(length)?.to_vec(),
        )))
    }
}

impl<'held> Lent<'held> for &'held OsStr {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        LentOsString::read(input).map(|text| held.hold(text).0.as_os_str())
    }
}

impl<'held> Lent<'held> for &'held Path {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        <&'held OsStr>::lend(input, held).map(Path::new)
    }
}
