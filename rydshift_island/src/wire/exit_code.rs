//! `process::ExitCode`: the status it ends a process with. Every exit code an island's target
//! makes is made of a byte, which the standard library reads only with an internal feature, so
//! the byte is found as the one whose exit code this one equals.

use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::process::ExitCode;
use crate::__rydshift_extern_std::vec::Vec;

use super::{Decode, Encode, Input, Malformed, TooLong};

impl Encode for ExitCode {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match (u8::MIN..=u8::MAX).find(|status| ExitCode::from(*status) == *self) {
            Some(status) => i32::from(status).encode(output),
            // Only a target whose statuses are wider than a byte has another, which no wire
            // holds: as many statuses as a byte says are fewer than it needs.
            None => Err(TooLong(usize::from(u8::MAX).saturating_add(1))),
        }
    }
}

impl Decode for ExitCode {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let status = i32::decode(input)?;
        u8::try_from(status)
            .map(ExitCode::from)
            .map_err(|_| Malformed::Status(status))
    }
}
