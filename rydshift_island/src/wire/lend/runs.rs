//! Runs of plain values lent to an island function: a slice, a vector or a boxed slice of numbers,
//! `bool`s or `char`s, which a function that reads addresses reads where the program's allocation
//! of it is (`allocations.rs`), in the copy its text is in too. Elements that own memory or borrow
//! have a row of their own (`rows.rs`).

use crate::__rydshift_extern_core::num::NonZero;
use crate::__rydshift_extern_core::{ptr, slice};
use crate::__rydshift_extern_std::mem::ManuallyDrop;
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::super::allocations::{self, Lasting, Placement};
use super::super::cells::Walker;
use super::super::forget::Forget;
use super::super::input::RunLength;
use super::super::parts::{exact_vec, take_elements, take_vector_layout};
use super::super::{Decode, Encode, Give, Input, Malformed, TooLong, encode_length};
use super::slices::LentVec;
use super::{Changing, Held, Lent, LentBox};

/// A value of the machine, whose bytes are all it is: none is padding, and it owns nothing.
trait Plain: Copy + Decode + Encode + Give + Forget + 'static {}

/// Text or a run in the island's copy of the program's allocation, which a value of its owner's
/// type refers to and never frees or grows.
pub(super) struct Lodged<Owner>(pub(super) ManuallyDrop<Owner>);

impl<Owner> Lodged<Owner> {
    pub(super) fn of(owner: Owner) -> Self {
        Lodged(ManuallyDrop::new(owner))
    }
}

impl<Owner> Forget for Lodged<Owner> {
    fn forget(self) {}
}

/// A run in the island's copy the function was lent to change, given back as it left it.
struct ChangedRun<Element> {
    at: *mut Element,
    length: usize,
}

impl<Element: Plain> ChangedRun<Element> {
    fn elements(&self) -> &[Element] {
        // SAFETY: the run is `length` elements the copy holds while the call lasts, and what the
        // function was lent of them is no longer used where they are read.
        unsafe { slice::from_raw_parts(self.at.cast_const(), self.length) }
    }
}

impl<Element: Plain> Give for ChangedRun<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.length, output)?;
        self.elements()
            .iter()
            .try_for_each(|element| element.encode(output))
    }
}

impl<Element: Plain> Forget for ChangedRun<Element> {
    fn forget(self) {}

    fn walk(&self, walker: &mut Walker) {
        self.elements()
            .iter()
            .for_each(|element| walker.visit(element));
    }
}

/// How long what `held` lends is borrowed.
pub(super) fn lasting(held: &Held) -> Lasting {
    if held.is_answered {
        Lasting::Longer
    } else {
        Lasting::Call
    }
}

/// Where `elements`, which start at the element `first` of `allocation`, are in the island's copy
/// of it, which has room for `room` of them from there.
fn placed<Element: Plain>(
    (allocation, first): (u64, usize),
    elements: &[Element],
    room: usize,
    lasting: Lasting,
) -> Result<*mut Element, Malformed> {
    let bytes = |count: usize| {
        count
            .checked_mul(size_of::<Element>())
            .ok_or(Malformed::Truncated)
    };
    // SAFETY: a plain value's bytes are all initialized, and are read while `elements` is lent.
    let lent =
        unsafe { slice::from_raw_parts(elements.as_ptr().cast::<u8>(), size_of_val(elements)) };
    // The copy is aligned as any plain value is, whose size is a multiple of its alignment.
    allocations::placed(allocation, bytes(first)?, lent, bytes(room)?, lasting)
        .map(<*mut u8>::cast::<Element>)
}

fn read<Element: Plain>(
    input: &mut Input<'_>,
) -> Result<(Vec<Element>, Option<Placement>), Malformed> {
    let RunLength { length, placement } = input.run_length()?;
    let elements = take_elements(input, length, Element::decode)?;
    Ok((elements, placement))
}

fn lend_elements<'held, Element: Plain>(
    input: &mut Input<'_>,
    held: &'held Held,
) -> Result<&'held [Element], Malformed> {
    let (elements, placement) = read::<Element>(input)?;
    let Some(placement) = placement else {
        return Ok(held.hold(LentVec(elements)).0.as_slice());
    };
    let at = placed(placement, &elements, elements.len(), lasting(held))?;
    // SAFETY: the copy holds the run while the program refers to the allocation, which it does
    // for as long as what it lent is held.
    Ok(unsafe { slice::from_raw_parts(at.cast_const(), elements.len()) })
}

fn lend_changed<'held, Element: Plain>(
    input: &mut Input<'_>,
    held: &'held Held,
) -> Result<Changing<'held, [Element]>, Malformed> {
    let (elements, placement) = read::<Element>(input)?;
    let Some(placement) = placement else {
        return Ok(Changing::lent(
            held.hold_changed(LentVec(elements))
                .into_mut()
                .0
                .as_mut_slice(),
        ));
    };
    let length = elements.len();
    let at = placed(placement, &elements, length, Lasting::Call)?;
    held.hold_changed(ChangedRun { at, length });
    // As for `lend_elements`: the program lends nothing else of a run it lends to change, and the
    // holder reads it again only once the call is over.
    Ok(Changing::placed(ptr::slice_from_raw_parts_mut(at, length)))
}

fn lend_vec<'held, Element: Plain>(
    input: &mut Input<'_>,
    held: &'held Held,
) -> Result<&'held Vec<Element>, Malformed> {
    let (elements, placement) = read::<Element>(input)?;
    let length = elements.len();
    let capacity = take_vector_layout::<Element>(input, length)?;
    let Some(placement) = placement else {
        return exact_vec(elements, capacity).map(|elements| held.hold(elements));
    };
    let at = placed(placement, &elements, capacity, lasting(held))?;
    // SAFETY: the copy has room for `capacity` elements from `at`, the first `length` of which are
    // the vector's. That the vector's own allocation holds them is asked for by what frees or
    // grows it, and nothing does: a shared reference to it is all that is lent, and it is never
    // dropped.
    let vector = unsafe { Vec::from_raw_parts(at, length, capacity) };
    Ok(&held.hold(Lodged::of(vector)).0)
}

fn lend_box<'held, Element: Plain>(
    input: &mut Input<'_>,
    held: &'held Held,
) -> Result<LentBox<'held, Box<[Element]>>, Malformed> {
    let (elements, placement) = read::<Element>(input)?;
    let Some(placement) = placement else {
        return Ok(LentBox(held.hold(elements.into_boxed_slice())));
    };
    let length = elements.len();
    let at = placed(placement, &elements, length, lasting(held))?;
    // SAFETY: the copy holds the run at `at`, and as for `lend_vec`, the box is lent shared and
    // never dropped.
    let boxed = unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(at, length)) };
    Ok(LentBox(&held.hold(Lodged::of(boxed)).0))
}

macro_rules! plain {
    ($($value:ty),* $(,)?) => {$(
        impl Plain for $value {}

        impl<'held> Lent<'held> for $value {
            fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
                <$value as Decode>::decode(input)
            }

            fn lend_elements(
                input: &mut Input<'_>,
                held: &'held Held,
            ) -> Result<&'held [Self], Malformed> {
                lend_elements(input, held)
            }

            fn lend_elements_changed(
                input: &mut Input<'_>,
                held: &'held Held,
            ) -> Result<Changing<'held, [Self]>, Malformed> {
                lend_changed(input, held)
            }

            fn lend_vec(
                input: &mut Input<'_>,
                held: &'held Held,
            ) -> Result<&'held Vec<Self>, Malformed> {
                lend_vec(input, held)
            }

            fn lend_box(
                input: &mut Input<'_>,
                held: &'held Held,
            ) -> Result<LentBox<'held, Box<[Self]>>, Malformed> {
                lend_box(input, held)
            }
        }
    )*};
}

plain!(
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
    NonZero<i8>,
    NonZero<i16>,
    NonZero<i32>,
    NonZero<i64>,
    NonZero<i128>,
    NonZero<isize>,
    NonZero<u8>,
    NonZero<u16>,
    NonZero<u32>,
    NonZero<u64>,
    NonZero<u128>,
    NonZero<usize>,
);
