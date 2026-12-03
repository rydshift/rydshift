//! How an export lends a function what it read for a parameter that borrows.

use std::any::Any;
use std::marker::PhantomData;

use super::{Decode, Encode, Input, Malformed, TooLong, encode_length};

/// Text held for a borrowed `str`, whose wire form has no owned capacity.
pub struct LentString(String);

impl Decode for LentString {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let bytes = input.take(length)?;
        let text = std::str::from_utf8(bytes).map_err(|_| Malformed::Text)?;
        Ok(LentString(text.to_owned()))
    }
}

/// Elements held for a borrowed slice, whose wire form has no owned capacity or layout.
pub struct LentVec<Element>(Vec<Element>);

impl<Element: Decode> Decode for LentVec<Element> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let mut elements = Vec::with_capacity(length.min(input.bytes.len()));
        for _ in 0..length {
            elements.push(Element::decode(input)?);
        }
        Ok(LentVec(elements))
    }
}

impl<Element: Encode> Encode for LentVec<Element> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.0.len(), output)?;
        self.0.iter().try_for_each(|element| element.encode(output))
    }
}

/// A parameter that borrows: a reference, or something made of references. An export reads
/// what such a parameter borrows into a value it holds for the length of the call, and
/// lends that to the function as the parameter the function declares.
pub trait Lent<'held>: Sized {
    /// What the export holds.
    type Held: Decode;

    fn lend(held: &'held Self::Held) -> Result<Self, Malformed>;
}

impl<'held, Value: Decode> Lent<'held> for &'held Value {
    type Held = Value;

    fn lend(held: &'held Value) -> Result<Self, Malformed> {
        Ok(held)
    }
}

impl<'held> Lent<'held> for &'held str {
    type Held = LentString;

    fn lend(held: &'held LentString) -> Result<Self, Malformed> {
        Ok(held.0.as_str())
    }
}

impl<'held, Element: Decode> Lent<'held> for &'held [Element] {
    type Held = LentVec<Element>;

    fn lend(held: &'held LentVec<Element>) -> Result<Self, Malformed> {
        Ok(held.0.as_slice())
    }
}

impl<'held, Value: Lent<'held>> Lent<'held> for Option<Value> {
    type Held = Option<Value::Held>;

    fn lend(held: &'held Self::Held) -> Result<Self, Malformed> {
        held.as_ref().map(Value::lend).transpose()
    }
}

/// What an export holds for a struct or an enum of the crate's that borrows: the variant read,
/// and what each of its fields borrows, in order. The codec names no field's type, so each is
/// held as whatever its field's type holds, and found again by that type as it is lent.
/// `Record` is the type at `'static`, which says how its fields are read
/// (`LentRecord::held`).
pub struct LentFields<Record> {
    variant: u32,
    fields: Vec<Box<dyn Any>>,
    record: PhantomData<fn() -> Record>,
}

/// A struct or an enum of the crate's whose values an export lends, at `'static`: reads what
/// each field of the variant read borrows, through `LentFields::read`.
pub trait LentRecord: Sized {
    fn held(input: &mut Input<'_>) -> Result<LentFields<Self>, Malformed>;
}

impl<Record: LentRecord> Decode for LentFields<Record> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Record::held(input)
    }
}

/// The type of what a field holds, inferred from the field: never a value.
pub struct Held<Value>(PhantomData<fn() -> Value>);

impl<Value> Held<Value> {
    /// The type a pattern that does not bind the field leaves to the one that does.
    pub fn new() -> Self {
        Held(PhantomData)
    }
}

impl<Value> Default for Held<Value> {
    fn default() -> Self {
        Self::new()
    }
}

/// What `field`, a field bound by a pattern of a record's type at `'static`, holds when lent.
pub fn held_of<Field: Lent<'static>>(_field: &Field) -> Held<Field::Held> {
    Held::new()
}

impl<Record> LentFields<Record> {
    /// Nothing yet read of the variant numbered `variant`.
    pub fn new(variant: u32) -> Self {
        LentFields {
            variant,
            fields: Vec::new(),
            record: PhantomData,
        }
    }

    /// The variant read, by its number.
    pub fn variant(&self) -> u32 {
        self.variant
    }

    /// Reads the next field, of the type `_field` says, which is never called: it binds the
    /// field by a pattern of the record's type.
    pub fn read<Value: Decode + 'static>(
        mut self,
        input: &mut Input<'_>,
        _field: impl FnOnce(&Record) -> Held<Value>,
    ) -> Result<Self, Malformed> {
        self.fields.push(Box::new(Value::decode(input)?));
        Ok(self)
    }

    /// The field numbered `index`, lent as its type at the length of the hold.
    pub fn field<'held, Field: Lent<'held>>(&'held self, index: usize) -> Result<Field, Malformed>
    where
        Field::Held: 'static,
    {
        let held = self
            .fields
            .get(index)
            .and_then(|held| held.downcast_ref::<Field::Held>())
            .ok_or(Malformed::Lent)?;
        Field::lend(held)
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
    type Held = LentVec<Element>;

    fn lend(held: &'held mut LentVec<Element>) -> Self {
        held.0.as_mut_slice()
    }
}

/// A number beside a borrow is lent as itself.
macro_rules! lent_as_themselves {
    ($($scalar:ty),*) => {$(
        impl<'held> Lent<'held> for $scalar {
            type Held = $scalar;

            fn lend(held: &'held $scalar) -> Result<Self, Malformed> {
                Ok(*held)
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

            fn lend(held: &'held Self::Held) -> Result<Self, Malformed> {
                Ok(($($field::lend(&held.$index)?,)+))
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
