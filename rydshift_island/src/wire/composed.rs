//! Options, results, `ControlFlow`, borrows and `Cow`: values made of others, written as those
//! are.

use crate::__rydshift_extern_std::ops::ControlFlow;
use crate::__rydshift_extern_std::task::Poll;
use crate::__rydshift_extern_std::{borrow::ToOwned, vec::Vec};

use super::cells::Walker;
use super::lend::{Held, Lent};
use super::parts::{take_control_flow, take_option, take_result};
use super::{Decode, Encode, Forget, Input, Malformed, TooLong, decode_variant, encode_variant};

impl<Value: Encode> Encode for Option<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            None => 0_u8.encode(output),
            Some(value) => {
                1_u8.encode(output)?;
                value.encode(output)
            }
        }
    }
}

impl<Value: Decode> Decode for Option<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_option(input, Value::decode)
    }
}

impl<Value: Encode, Failure: Encode> Encode for Result<Value, Failure> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            Ok(value) => {
                0_u8.encode(output)?;
                value.encode(output)
            }
            Err(failure) => {
                1_u8.encode(output)?;
                failure.encode(output)
            }
        }
    }
}

impl<Value: Decode, Failure: Decode> Decode for Result<Value, Failure> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_result(input, Value::decode, Failure::decode)
    }
}

/// A `ControlFlow` in the order of its variants: what continues, then what breaks.
impl<Broken: Encode, Continued: Encode> Encode for ControlFlow<Broken, Continued> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            ControlFlow::Continue(value) => {
                0_u8.encode(output)?;
                value.encode(output)
            }
            ControlFlow::Break(value) => {
                1_u8.encode(output)?;
                value.encode(output)
            }
        }
    }
}

impl<Broken: Decode, Continued: Decode> Decode for ControlFlow<Broken, Continued> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_control_flow(input, Broken::decode, Continued::decode)
    }
}

/// A `Poll` in the order of its variants: what is ready, then that it is pending.
impl<Value: Encode> Encode for Poll<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            Poll::Ready(value) => {
                encode_variant(0, output)?;
                value.encode(output)
            }
            Poll::Pending => encode_variant(1, output),
        }
    }
}

impl<Value: Decode> Decode for Poll<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match decode_variant(input)? {
            0 => Value::decode(input).map(Poll::Ready),
            1 => Ok(Poll::Pending),
            variant => Err(Malformed::Variant(variant)),
        }
    }
}

/// What a shared reference refers to is shown: the island keeps holding it. One to a value the
/// call lent is noted where the program reads its address (`lent_values.rs`).
impl<Value: Encode + ?Sized> Encode for &Value {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        super::lent_values::given(*self, output);
        super::shared::showing(|| (**self).encode(output))
    }
}

impl<Value: Encode + ?Sized> Encode for &mut Value {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        if super::cells::referred::in_cell() {
            return super::cells::referred::write(&**self, output);
        }
        (**self).encode(output)
    }
}

/// A mutable reference is read where a cell holds it alone (`cells/referred.rs`).
impl<Value: Decode + Encode + super::Give> Decode for &mut Value {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        if !super::cells::referred::in_cell() {
            return Err(Malformed::Cell);
        }
        let (number, waits) = super::cells::referred::numbered(input)?;
        if let Some(kept) = Value::referred(input)? {
            // SAFETY: `referred` reads where the island keeps a value the host holds, which the
            // cell lends only through this reference.
            return unsafe { super::cells::referred::kept_place(number, waits, kept) };
        }
        super::cells::referred::read_numbered(
            number,
            waits,
            input,
            Value::decode,
            Some(super::cells::referred::home_of::<Value>),
        )
    }
}

impl<Element: Decode + Encode> Decode for &mut [Element] {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        if !super::cells::referred::in_cell() {
            return Err(Malformed::Cell);
        }
        super::cells::referred::read_slice(
            input,
            Element::decode,
            Some(super::cells::referred::home_of_slice::<Element>),
        )
    }
}

impl Decode for &mut str {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        if !super::cells::referred::in_cell() {
            return Err(Malformed::Cell);
        }
        super::cells::referred::read_text(input, Some(super::cells::referred::home_of_text))
    }
}

/// A `Cow` is which it is, borrowed or owned, then what it borrows or owns. It is given back
/// and never read: the island has nothing to borrow for one it would read.
impl<Borrowed: Encode + ToOwned + ?Sized> Encode for std::borrow::Cow<'_, Borrowed>
where
    Borrowed::Owned: Encode,
{
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            std::borrow::Cow::Borrowed(borrowed) => {
                encode_variant(0, output)?;
                borrowed.encode(output)
            }
            std::borrow::Cow::Owned(owned) => {
                encode_variant(1, output)?;
                owned.encode(output)
            }
        }
    }
}

/// Which it is, then what it borrows, held by the export, or what it owns.
impl<'held, Borrowed: ToOwned + ?Sized> Lent<'held> for std::borrow::Cow<'held, Borrowed>
where
    &'held Borrowed: Lent<'held>,
    Borrowed::Owned: Lent<'held>,
{
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        match decode_variant(input)? {
            0 => <&Borrowed>::lend(input, held).map(std::borrow::Cow::Borrowed),
            1 => <Borrowed::Owned>::lend(input, held).map(std::borrow::Cow::Owned),
            variant => Err(Malformed::Variant(variant)),
        }
    }
}

impl<Borrowed: ToOwned + ?Sized> Forget for std::borrow::Cow<'_, Borrowed>
where
    Borrowed::Owned: Forget,
{
    fn forget(self) {
        match self {
            std::borrow::Cow::Borrowed(_) => {}
            std::borrow::Cow::Owned(owned) => owned.forget(),
        }
    }

    fn walk(&self, walker: &mut Walker) {
        match self {
            std::borrow::Cow::Borrowed(_) => {}
            std::borrow::Cow::Owned(owned) => walker.visit(owned),
        }
    }
}
