//! `time::Duration`: its whole seconds, then the nanoseconds of a second beyond them.

use crate::__rydshift_extern_std::time::Duration;
use crate::__rydshift_extern_std::vec::Vec;

use super::{Decode, Encode, Input, Malformed, TooLong};

const NANOSECONDS: u32 = 1_000_000_000;

impl Encode for Duration {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.as_secs().encode(output)?;
        self.subsec_nanos().encode(output)
    }
}

impl Decode for Duration {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let seconds = u64::decode(input)?;
        let beyond = u32::decode(input)?;
        // `Duration::new` would carry a second of them, and panics where there is no room to.
        if beyond >= NANOSECONDS {
            return Err(Malformed::Nanoseconds(beyond));
        }
        Ok(Duration::new(seconds, beyond))
    }
}
