//! Fallible conversions from `char` to the integer types the standard library implements.

use std::convert::TryFrom;

pub fn main() {
    println!("{:?}", u8::try_from('A'));
    println!("{:?}", u8::try_from('€'));
    println!("{:?}", u16::try_from('⚧'));
    println!("{:?}", u16::try_from('🥷'));
    println!("{:?}", usize::try_from('􏿿'));
}
