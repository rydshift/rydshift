//! A formatter lent to the island formats as the host's does.

use std::fmt::{self, Display};
use std::{borrow::ToOwned, format, string::String, vec::Vec};

use crate::wire::format::Spec;
use crate::wire::{Decode, Encode, Input, Malformed};

/// The bytes of a spec: fill, alignment, sign, alternate, zero padding, width, precision and
/// hex debug, as the host writes them.
fn spec(
    fill: char,
    numbers: [u8; 4],
    width: Option<u16>,
    precision: Option<u16>,
    hex: u8,
) -> Vec<u8> {
    let [align, sign, alternate, zero] = numbers;
    let mut bytes = Vec::new();
    let written = fill
        .encode(&mut bytes)
        .and_then(|()| [align, sign, alternate, zero].encode(&mut bytes))
        .and_then(|()| width.encode(&mut bytes))
        .and_then(|()| precision.encode(&mut bytes))
        .and_then(|()| hex.encode(&mut bytes));
    assert_eq!(written, Ok(()));
    bytes
}

/// `value` formatted with the spec in `bytes`.
fn formatted(bytes: &[u8], value: &dyn Display) -> Result<String, Malformed> {
    let mut input = Input::new(bytes);
    let spec = Spec::decode(&mut input)?;
    input.finish()?;
    let mut written = String::new();
    let mut formatter = spec.formatter(&mut written);
    assert_eq!(value.fmt(&mut formatter), Ok(()));
    Ok(written)
}

#[test]
fn a_lent_formatter_has_the_options_the_host_wrote() {
    assert_eq!(
        formatted(&spec(' ', [0, 0, 0, 0], None, None, 0), &42),
        Ok("42".to_owned())
    );
    assert_eq!(
        formatted(&spec('*', [2, 0, 0, 0], Some(6), None, 0), &42),
        Ok(format!("{:*>6}", 42))
    );
    assert_eq!(
        formatted(&spec(' ', [0, 1, 0, 1], Some(6), None, 0), &42),
        Ok(format!("{:+06}", 42))
    );
    assert_eq!(
        formatted(&spec('\u{e9}', [3, 0, 0, 0], Some(9), Some(2), 0), &1.5_f64),
        Ok(format!("{:\u{e9}^9.2}", 1.5_f64))
    );
    assert_eq!(
        formatted(&spec(' ', [1, 0, 0, 0], Some(5), Some(2), 0), &"text"),
        Ok(format!("{:<5.2}", "text"))
    );
}

#[test]
fn a_spec_that_names_no_option_is_refused() {
    assert_eq!(
        formatted(&spec(' ', [4, 0, 0, 0], None, None, 0), &1),
        Err(Malformed::Tag(4))
    );
    assert_eq!(
        formatted(&spec(' ', [0, 3, 0, 0], None, None, 0), &1),
        Err(Malformed::Tag(3))
    );
    assert_eq!(
        formatted(&spec(' ', [0, 0, 0, 0], None, None, 3), &1),
        Err(Malformed::Tag(3))
    );
}

#[test]
fn a_formatter_s_error_crosses_as_nothing() {
    let mut bytes = Vec::new();
    assert_eq!(fmt::Error.encode(&mut bytes), Ok(()));
    assert!(bytes.is_empty());
    assert_eq!(fmt::Error::decode(&mut Input::new(&[])), Ok(fmt::Error));
}
