//! A formatter lent to the island. The host writes how the value is to be formatted, the island
//! formats it with a formatter of the same options into text of its own, and the host writes
//! that text where its formatter writes. A spec is its fill as a `char`, its alignment, its
//! sign, whether it is alternate, whether it pads with zeros, its width and its precision as
//! options of `u16`, and how it writes integers in `Debug`. The island writes the options of a
//! formatter of its own the same way, for the host to format an error of its own with.

use crate::__rydshift_extern_std::fmt::{
    self, Alignment, DebugAsHex, Formatter, FormattingOptions, Sign,
};
use crate::__rydshift_extern_std::{convert::TryFrom, string::String, vec::Vec};

use super::{Decode, Encode, Input, Malformed, TooLong};

/// How a value is to be formatted, as the host's formatter says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spec(FormattingOptions);

/// The option a byte names, of those `options` lists in the order the byte counts them, with 0
/// for none.
fn named<Named: Copy>(byte: u8, options: &[Named]) -> Result<Option<Named>, Malformed> {
    match byte.checked_sub(1) {
        None => Ok(None),
        Some(index) => options
            .get(usize::from(index))
            .copied()
            .map(Some)
            .ok_or(Malformed::Tag(byte)),
    }
}

const ALIGNMENTS: [Alignment; 3] = [Alignment::Left, Alignment::Right, Alignment::Center];
const SIGNS: [Sign; 2] = [Sign::Plus, Sign::Minus];
const HEXES: [DebugAsHex; 2] = [DebugAsHex::Lower, DebugAsHex::Upper];

impl Decode for Spec {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let mut options = FormattingOptions::new();
        options
            .fill(char::decode(input)?)
            .align(named(u8::decode(input)?, &ALIGNMENTS)?)
            .sign(named(u8::decode(input)?, &SIGNS)?)
            .alternate(bool::decode(input)?)
            .sign_aware_zero_pad(bool::decode(input)?)
            .width(Option::<u16>::decode(input)?)
            .precision(Option::<u16>::decode(input)?)
            .debug_as_hex(named(u8::decode(input)?, &HEXES)?);
        Ok(Spec(options))
    }
}

/// The byte that names `option`, of those `options` lists, with 0 for none.
fn naming<Named: Copy + PartialEq>(option: Option<Named>, options: &[Named]) -> u8 {
    option
        .and_then(|option| options.iter().position(|listed| *listed == option))
        .and_then(|index| u8::try_from(index).ok())
        .map_or(0, |index| index.saturating_add(1))
}

/// The options of a formatter of the island's, written for the host to format with, the same
/// way the host writes its own: an error of the host's that the island formats.
impl Encode for Spec {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let options = self.0;
        options.get_fill().encode(output)?;
        naming(options.get_align(), &ALIGNMENTS).encode(output)?;
        naming(options.get_sign(), &SIGNS).encode(output)?;
        options.get_alternate().encode(output)?;
        options.get_sign_aware_zero_pad().encode(output)?;
        options.get_width().encode(output)?;
        options.get_precision().encode(output)?;
        naming(options.get_debug_as_hex(), &HEXES).encode(output)
    }
}

impl Spec {
    /// The options `formatter` formats by.
    pub fn of(formatter: &Formatter<'_>) -> Spec {
        Spec(formatter.options())
    }

    /// A formatter of these options that writes into `written`.
    pub fn formatter<'written>(&self, written: &'written mut String) -> Formatter<'written> {
        self.0.create_formatter(written)
    }
}

/// A formatter's error carries nothing, and crosses as nothing.
impl Encode for fmt::Error {
    fn encode(&self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        Ok(())
    }
}

impl Decode for fmt::Error {
    fn decode(_input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(fmt::Error)
    }
}
