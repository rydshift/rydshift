//! A struct and an enum that borrow, lent to a function: the export holds what each field
//! borrows and builds the value over it, as the compiler writes it, naming no field's type.

use super::{support, wire};

/// Rules over what they borrow.
#[derive(Debug)]
struct Rules<'rules> {
    names: &'rules [u16],
    message: Option<&'rules str>,
}

/// An enum that borrows in one variant.
#[derive(Debug)]
enum Shape<'shape> {
    Empty,
    Named(&'shape str, Rules<'shape>),
}

/// A function as a crate declares one, taking what borrows by value.
fn described(shape: Shape<'_>, rules: Rules<'_>) -> String {
    format!("{shape:?} {rules:?}")
}

impl<'held> wire::lend::Lent<'held> for Rules<'held> {
    type Held = wire::lend::LentFields<Rules<'static>>;

    fn lend(held: &'held Self::Held) -> Result<Self, wire::Malformed> {
        Ok(Self {
            names: held.field(0)?,
            message: held.field(1)?,
        })
    }
}

impl wire::lend::LentRecord for Rules<'static> {
    fn held(input: &mut wire::Input<'_>) -> Result<wire::lend::LentFields<Self>, wire::Malformed> {
        let held = wire::lend::LentFields::new(0);
        let held = held.read(input, |record: &Self| {
            let Self { names: field, .. } = record;
            wire::lend::held_of(field)
        })?;
        let held = held.read(input, |record: &Self| {
            let Self { message: field, .. } = record;
            wire::lend::held_of(field)
        })?;
        Ok(held)
    }
}

impl<'held> wire::lend::Lent<'held> for Shape<'held> {
    type Held = wire::lend::LentFields<Shape<'static>>;

    fn lend(held: &'held Self::Held) -> Result<Self, wire::Malformed> {
        match held.variant() {
            0 => Ok(Self::Empty),
            1 => Ok(Self::Named(held.field(0)?, held.field(1)?)),
            index => Err(wire::Malformed::Variant(index)),
        }
    }
}

impl wire::lend::LentRecord for Shape<'static> {
    fn held(input: &mut wire::Input<'_>) -> Result<wire::lend::LentFields<Self>, wire::Malformed> {
        match wire::decode_variant(input)? {
            0 => Ok(wire::lend::LentFields::new(0)),
            1 => {
                let held = wire::lend::LentFields::new(1);
                let held = held.read(input, |record: &Self| {
                    if let Self::Named(field, ..) = record {
                        wire::lend::held_of(field)
                    } else {
                        wire::lend::Held::new()
                    }
                })?;
                let held = held.read(input, |record: &Self| {
                    if let Self::Named(_, field, ..) = record {
                        wire::lend::held_of(field)
                    } else {
                        wire::lend::Held::new()
                    }
                })?;
                Ok(held)
            }
            index => Err(wire::Malformed::Variant(index)),
        }
    }
}

/// The export the compiler writes for `described`.
#[unsafe(no_mangle)]
pub extern "C" fn probe_described() {
    support::answered(|input, output| {
        let mut input = wire::Input::new(input);
        let held0 = wire::Decode::decode(&mut input)?;
        let lent0 = wire::lend::Lent::lend(&held0)?;
        let held1 = wire::Decode::decode(&mut input)?;
        let lent1 = wire::lend::Lent::lend(&held1)?;
        input.finish()?;
        let answer = described(lent0, lent1);
        wire::Encode::encode(&answer, output)?;
        Result::<(), wire::Fault>::Ok(())
    });
}
