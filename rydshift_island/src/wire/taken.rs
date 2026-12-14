//! How an export lends an owned value beside a borrow, behind a shared reference: the copy it
//! reads is moved into the value it lends, which is let go of after the call without the
//! program's destructors, as the copy would have been.

use crate::__rydshift_extern_std::cell::Cell;
use crate::__rydshift_extern_std::cmp::Reverse;
use crate::__rydshift_extern_std::collections::{BinaryHeap, LinkedList};
use crate::__rydshift_extern_std::num::{Saturating, Wrapping};
use crate::__rydshift_extern_std::ops::{
    Bound, Range, RangeFrom, RangeFull, RangeTo, RangeToInclusive,
};
use crate::__rydshift_extern_std::{boxed::Box, string::String, vec::Vec};

use super::forget::Forget;
use super::lend::Lent;
use super::{Decode, Input, Malformed};

/// The copy of an owned value an export reads, until it is moved into what it lends.
pub struct Taken<Value: Forget>(Cell<Option<Value>>);

impl<Value: Forget> Taken<Value> {
    /// The copy, moved out once: a second lend of it is a fault of the codec.
    pub fn take(&self) -> Result<Value, Malformed> {
        self.0.take().ok_or(Malformed::Lent)
    }
}

impl<Value: Decode + Forget> Decode for Taken<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Value::decode(input).map(|value| Taken(Cell::new(Some(value))))
    }
}

/// A copy inside another lets go of what it holds as it drops.
impl<Value: Forget> Forget for Taken<Value> {
    fn forget(self) {}
}

/// A copy never lent is let go of as the export ends.
impl<Value: Forget> Drop for Taken<Value> {
    fn drop(&mut self) {
        if let Some(value) = self.0.take() {
            value.forget();
        }
    }
}

/// Each owned type of the standard library beside a borrow is lent as the copy read of it.
macro_rules! lent_as_taken {
    ($(<$($parameter:ident),*> $owned:ty;)*) => {$(
        impl<'held, $($parameter: Decode + Forget),*> Lent<'held> for $owned {
            type Held = Taken<Self>;

            fn lend(held: &'held Taken<Self>) -> Result<Self, Malformed> {
                held.take()
            }
        }
    )*};
}

lent_as_taken! {
    <> String;
    <> Box<str>;
    <> std::io::Error;
    <> std::fmt::Error;
    <> std::string::FromUtf8Error;
    <Element> Vec<Element>;
    <Element> Box<[Element]>;
    <Value> Box<Value>;
    <Value, Failure> Result<Value, Failure>;
    <Broken, Continued> std::ops::ControlFlow<Broken, Continued>;
    <Index> Range<Index>;
    <Index> RangeFrom<Index>;
    <Index> RangeTo<Index>;
    <Index> RangeToInclusive<Index>;
    <> RangeFull;
    <Value> Bound<Value>;
    <Value> Reverse<Value>;
    <Value> Wrapping<Value>;
    <Value> Saturating<Value>;
    <Element> LinkedList<Element>;
    <Element> BinaryHeap<Element>;
    <State> std::hash::BuildHasherDefault<State>;
}

#[cfg(rydshift_tables)]
lent_as_taken! {
    <> std::hash::RandomState;
    <Key, Value, State> std::collections::HashMap<Key, Value, State>;
    <Element, State> std::collections::HashSet<Element, State>;
    <Key, Value> std::collections::BTreeMap<Key, Value>;
    <Element> std::collections::BTreeSet<Element>;
    <Element> std::collections::VecDeque<Element>;
    <Index> std::ops::RangeInclusive<Index>;
}

#[cfg(any(unix, target_os = "wasi"))]
lent_as_taken! {
    <> std::ffi::OsString;
    <> std::path::PathBuf;
}

impl<'held, Element: Decode + Forget, const LENGTH: usize> Lent<'held> for [Element; LENGTH] {
    type Held = Taken<Self>;

    fn lend(held: &'held Taken<Self>) -> Result<Self, Malformed> {
        held.take()
    }
}
