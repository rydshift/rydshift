//! `io::IoSlice`: the bytes it views, written as a slice of them is. The program reads them into
//! a slice of its own, which is what it holds a buffer of vectored io as.

use crate::__rydshift_extern_std::io::IoSlice;
use crate::__rydshift_extern_std::vec::Vec;

use super::{Encode, TooLong};

impl Encode for IoSlice<'_> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let bytes: &[u8] = self;
        bytes.encode(output)
    }
}
