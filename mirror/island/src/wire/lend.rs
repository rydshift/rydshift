//! How an export lends a function what it read for a parameter that borrows.

use super::{Decode, Encode};

/// A parameter that borrows: a reference, or something made of references. An export reads
/// what such a parameter borrows into a value it holds for the length of the call, and
/// lends that to the function as the parameter the function declares.
pub trait Lent<'held>: Sized {
    /// What the export holds.
    type Held: Decode;

    fn lend(held: &'held Self::Held) -> Self;
}

impl<'held, Value: Decode> Lent<'held> for &'held Value {
    type Held = Value;

    fn lend(held: &'held Value) -> Self {
        held
    }
}

impl<'held> Lent<'held> for &'held str {
    type Held = String;

    fn lend(held: &'held String) -> Self {
        held.as_str()
    }
}

impl<'held, Element: Decode> Lent<'held> for &'held [Element] {
    type Held = Vec<Element>;

    fn lend(held: &'held Vec<Element>) -> Self {
        held.as_slice()
    }
}

impl<'held, Value: Lent<'held>> Lent<'held> for Option<Value> {
    type Held = Option<Value::Held>;

    fn lend(held: &'held Self::Held) -> Self {
        held.as_ref().map(Value::lend)
    }
}

/// A parameter that borrows to change. The export holds what it borrows, lends that for
/// the call, and writes it back afterwards, so that what the function changed is changed
/// for whoever lent it.
pub trait LentMut<'held>: Sized {
    /// What the export holds.
    type Held: Decode + Encode;

    fn lend(held: &'held mut Self::Held) -> Self;
}

impl<'held, Value: Decode + Encode> LentMut<'held> for &'held mut Value {
    type Held = Value;

    fn lend(held: &'held mut Value) -> Self {
        held
    }
}

impl<'held, Element: Decode + Encode> LentMut<'held> for &'held mut [Element] {
    type Held = Vec<Element>;

    fn lend(held: &'held mut Vec<Element>) -> Self {
        held.as_mut_slice()
    }
}

/// A number beside a borrow is lent as itself.
macro_rules! lent_as_themselves {
    ($($scalar:ty),*) => {$(
        impl<'held> Lent<'held> for $scalar {
            type Held = $scalar;

            fn lend(held: &'held $scalar) -> Self {
                *held
            }
        }
    )*};
}

lent_as_themselves!(
    bool, char, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

macro_rules! lent_tuples {
    ($(($($field:ident $index:tt),+))*) => {$(
        impl<'held, $($field: Lent<'held>),+> Lent<'held> for ($($field,)+) {
            type Held = ($($field::Held,)+);

            fn lend(held: &'held Self::Held) -> Self {
                ($($field::lend(&held.$index),)+)
            }
        }
    )*};
}

lent_tuples! {
    (First 0)
    (First 0, Second 1)
    (First 0, Second 1, Third 2)
    (First 0, Second 1, Third 2, Fourth 3)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5, Seventh 6)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5, Seventh 6, Eighth 7)
}
