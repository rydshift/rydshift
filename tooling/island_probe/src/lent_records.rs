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
    fn lend(
        input: &mut wire::Input<'_>,
        held: &'held wire::lend::Held,
    ) -> Result<Self, wire::Malformed> {
        Ok(Self {
            names: wire::lend::Lent::lend(input, held)?,
            message: wire::lend::Lent::lend(input, held)?,
        })
    }
}

impl wire::Forget for Rules<'_> {
    fn forget(self) {
        match self {
            Self { names, message } => {
                wire::Forget::forget(names);
                wire::Forget::forget(message);
            }
        }
    }
}

impl<'held> wire::lend::Lent<'held> for Shape<'held> {
    fn lend(
        input: &mut wire::Input<'_>,
        held: &'held wire::lend::Held,
    ) -> Result<Self, wire::Malformed> {
        match wire::decode_variant(input)? {
            0 => Ok(Self::Empty),
            1 => Ok(Self::Named(
                wire::lend::Lent::lend(input, held)?,
                wire::lend::Lent::lend(input, held)?,
            )),
            index => Err(wire::Malformed::Variant(index)),
        }
    }
}

impl wire::Forget for Shape<'_> {
    fn forget(self) {
        match self {
            Self::Empty => {}
            Self::Named(name, rules) => {
                wire::Forget::forget(name);
                wire::Forget::forget(rules);
            }
        }
    }
}

/// The export the compiler writes for `described`.
#[unsafe(no_mangle)]
pub extern "C" fn probe_described() {
    support::answered(|input, output| {
        let _kept = wire::kept::Frame::enter();
        let mut input = wire::Input::new(input);
        let held0 = wire::lend::Held::new();
        let lent0 = input.giving_up(|input| wire::lend::Lent::lend(input, &held0))?;
        let held1 = wire::lend::Held::new();
        let lent1 = input.giving_up(|input| wire::lend::Lent::lend(input, &held1))?;
        input.finish()?;
        let answer = described(lent0, lent1);
        wire::Encode::encode(&answer, output)?;
        Result::<(), wire::Fault>::Ok(())
    });
}
