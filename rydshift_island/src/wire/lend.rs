//! How an export lends a function what it read for a parameter that borrows.

use crate::__rydshift_extern_std::marker::PhantomData;
use crate::__rydshift_extern_std::{any::Any, borrow::ToOwned};
use crate::__rydshift_extern_std::{boxed::Box, string::String, vec::Vec};

use super::forget::{Copied, Forget};
use super::{Decode, Give, Input, Malformed, TooLong, encode_length};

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

/// Elements held for a borrowed slice, whose wire form has no owned capacity or layout. What is
/// left of them once the call is over is a copy of the program's, let go of without its
/// destructors.
pub struct LentVec<Element: Forget>(Vec<Element>);

/// Held inside another holder, it lets go of its elements as it drops.
impl<Element: Forget> Forget for LentVec<Element> {
    fn forget(self) {}
}

impl<Element: Forget> Drop for LentVec<Element> {
    fn drop(&mut self) {
        std::mem::take(&mut self.0).forget();
    }
}

impl<Element: Decode + Forget> Decode for LentVec<Element> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let mut elements = Vec::with_capacity(length.min(input.bytes.len()));
        for _ in 0..length {
            elements.push(Element::decode(input)?);
        }
        Ok(LentVec(elements))
    }
}

/// A slice lent to change is written back as a slice is, each element moved.
impl<Element: Give + Forget> Give for LentVec<Element> {
    fn give(mut self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let elements = std::mem::take(&mut self.0);
        encode_length(elements.len(), output)?;
        elements
            .into_iter()
            .try_for_each(|element| element.give(output))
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

/// What is read for a shared borrow is a copy of the program's value, which the program drops.
impl<Value: Decode + Forget> Decode for Copied<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Value::decode(input).map(Copied::new)
    }
}

impl<'held, Value: Decode + Forget> Lent<'held> for &'held Value {
    type Held = Copied<Value>;

    fn lend(held: &'held Copied<Value>) -> Result<Self, Malformed> {
        held.get().ok_or(Malformed::Lent)
    }
}

impl<'held> Lent<'held> for &'held str {
    type Held = LentString;

    fn lend(held: &'held LentString) -> Result<Self, Malformed> {
        Ok(held.0.as_str())
    }
}

impl<'held, Element: Decode + Forget> Lent<'held> for &'held [Element] {
    type Held = LentVec<Element>;

    fn lend(held: &'held LentVec<Element>) -> Result<Self, Malformed> {
        Ok(held.0.as_slice())
    }
}

/// A marker holds no value, so it is lent as itself and nothing of it is read.
impl<'held, Marked: ?Sized> Lent<'held> for PhantomData<Marked> {
    type Held = PhantomData<Marked>;

    fn lend(_held: &'held PhantomData<Marked>) -> Result<Self, Malformed> {
        Ok(PhantomData)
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
    fields: Vec<Box<dyn HeldField>>,
    record: PhantomData<fn() -> Record>,
}

/// What a field of a record lent for the call holds: a copy of the program's, let go of without
/// its destructors once the call is over.
trait HeldField: Any {
    fn forget(self: Box<Self>);

    fn held(&self) -> &dyn Any;
}

impl<Value: Forget + Any> HeldField for Value {
    fn forget(self: Box<Self>) {
        (*self).forget();
    }

    fn held(&self) -> &dyn Any {
        self
    }
}

/// Held inside another holder, it lets go of its fields as it drops.
impl<Record> Forget for LentFields<Record> {
    fn forget(self) {}
}

impl<Record> Drop for LentFields<Record> {
    fn drop(&mut self) {
        std::mem::take(&mut self.fields)
            .into_iter()
            .for_each(HeldField::forget);
    }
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
    pub fn read<Value: Decode + Forget + 'static>(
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
            .and_then(|held| HeldField::held(&**held).downcast_ref::<Field::Held>())
            .ok_or(Malformed::Lent)?;
        Field::lend(held)
    }
}

/// A parameter that borrows to change. The export holds what it borrows, lends that for
/// the call, and writes it back afterwards, so that what the function changed is changed
/// for whoever lent it.
pub trait LentMut<'held>: Sized {
    /// What the export holds.
    type Held: Decode + Give;

    fn lend(held: &'held mut Self::Held) -> Self;
}

impl<'held, Value: Decode + Give> LentMut<'held> for &'held mut Value {
    type Held = Value;

    fn lend(held: &'held mut Value) -> Self {
        held
    }
}

impl<'held, Element: Decode + Give + Forget> LentMut<'held> for &'held mut [Element] {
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
    bool,
    char,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    f32,
    f64,
    std::cmp::Ordering,
    std::process::ExitCode,
    std::time::Duration,
    std::net::IpAddr,
    std::net::Ipv4Addr,
    std::net::Ipv6Addr,
    std::net::SocketAddr,
    std::net::SocketAddrV4,
    std::net::SocketAddrV6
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
