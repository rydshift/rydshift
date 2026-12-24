//! The value of an allocation the program and the island share, as it crosses: read, written,
//! and let go of without the program's destructors (`shared.rs`).

use super::cells;
use super::forget::Forget;
use super::handle::Address;
use super::located::Target;
use super::{Decode, Encode, Give, Input, Malformed, TooLong, encode_length, lent_values};
use crate::__rydshift_extern_std::convert::TryFrom;

pub mod wide;

use crate::__rydshift_extern_core::mem::{ManuallyDrop, MaybeUninit};
use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::{boxed::Box, rc, sync, vec::Vec};

/// What becomes of a value whose last strong reference the program let go of: the program has its
/// own copy of one that holds nothing but itself, and takes back the parts of any other.
pub enum Parted<'output> {
    Forgotten,
    Given(&'output mut Vec<u8>),
}

impl Parted<'_> {
    fn take<Value: Give + Forget>(self, value: Value) -> Result<(), TooLong> {
        match self {
            Parted::Forgotten => value.forget(),
            Parted::Given(output) => value.give(output)?,
        }
        Ok(())
    }
}

/// What each kind of pointer does of an allocation of the value.
macro_rules! pointed_declared {
    ($($module:ident $pointer:ident $new:ident $reserve:ident $fill:ident $let_go:ident $dead:ident;)*) => {$(
        fn $new(read: Self::Read) -> $module::$pointer<Self>;

        /// An allocation for the value `input` has next, which a reference inside the value may
        /// name: none of one that holds no reference.
        fn $reserve(input: &Input<'_>) -> Option<*const Self>;

        /// The strong reference to what `$reserve` gave, whose value is `read`.
        ///
        /// # Safety
        ///
        /// `at` is what `$reserve` gave, filled once.
        unsafe fn $fill(at: *const Self, read: Self::Read) -> $module::$pointer<Self>;

        /// Lets go of a strong reference, and of the value as `parted` says, with no destructor of
        /// the program's, where it was the last: true where it was.
        fn $let_go(held: $module::$pointer<Self>, parted: Parted<'_>) -> Result<bool, TooLong>;

        /// A weak reference to an allocation whose value was dropped, of the value the metadata
        /// `extent` is the word of, where only a pointer knows its size.
        fn $dead(extent: usize) -> $module::Weak<Self>;
    )*};
}

/// The value of a shared allocation, as it crosses.
pub trait Held {
    /// What the value is read as before it is shared.
    type Read;

    fn read(input: &mut Input<'_>) -> Result<Self::Read, Malformed>;

    /// Where the value `input` has next is already, the only value of an allocation.
    fn kept(_input: &Input<'_>) -> Option<*const Self> {
        None
    }

    /// Reads past where the value `kept` found is.
    fn skip_kept(input: &mut Input<'_>) -> Result<(), Malformed> {
        Address::decode(input).map(drop)
    }

    /// The word of the metadata of the program's pointer to a value it dropped before the island
    /// saw it, which follows the counts of its allocation where only a pointer knows its size.
    fn dropped_extent(_input: &mut Input<'_>) -> Result<usize, Malformed> {
        Ok(0)
    }

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong>;

    /// The path of parts to `target` in the value, where it is there: nowhere in one that has no
    /// parts of its own, as text and a value that stays in the island.
    fn located(&self, _target: Target) -> Option<Vec<u32>> {
        None
    }

    /// Gives the cells of `numbers` in the value, which is where it stays, their addresses, and
    /// each shared allocation in it what the program makes references of.
    fn place(&self, numbers: Vec<u64>);

    pointed_declared! {
        sync Arc arc reserve_arc fill_arc let_go_arc dead_arc;
        rc Rc rc reserve_rc fill_rc let_go_rc dead_rc;
    }
}

macro_rules! pointed {
    ($($module:ident $pointer:ident $new:ident $reserve:ident $fill:ident $let_go:ident $dead:ident;)*) => {$(
        fn $new(read: Value) -> $module::$pointer<Value> {
            $module::$pointer::new(read)
        }

        fn $reserve(input: &Input<'_>) -> Option<*const Value> {
            if let Some(kept) = <Value as Decode>::kept(input) {
                return Some(kept);
            }
            Some($module::$pointer::into_raw($module::$pointer::<Value>::new_uninit()).cast())
        }

        unsafe fn $fill(at: *const Value, read: Value) -> $module::$pointer<Value> {
            // SAFETY: the caller says `at` is an allocation of the one strong reference made
            // here, whose value nothing reads before it is written.
            unsafe {
                ptr::write(at.cast_mut(), read);
                $module::$pointer::from_raw(at)
            }
        }

        fn $let_go(held: $module::$pointer<Value>, parted: Parted<'_>) -> Result<bool, TooLong> {
            match $module::$pointer::into_inner(held) {
                Some(value) => parted.take(value).map(|()| true),
                None => Ok(false),
            }
        }

        fn $dead(_extent: usize) -> $module::Weak<Value> {
            let reserved = $module::$pointer::<Value>::new_uninit();
            let dead: *const MaybeUninit<Value> = $module::$pointer::downgrade(&reserved).into_raw();
            // SAFETY: a `MaybeUninit<Value>` is laid out as a `Value`, which a weak reference
            // reads nothing of once no strong one is left.
            unsafe { $module::Weak::from_raw(dead.cast()) }
        }
    )*};
}

impl<Value: Decode + Encode + Give + Forget> Held for Value {
    type Read = Value;

    fn read(input: &mut Input<'_>) -> Result<Value, Malformed> {
        Value::decode(input)
    }

    fn kept(input: &Input<'_>) -> Option<*const Value> {
        <Value as Decode>::kept(input)
    }

    fn located(&self, target: Target) -> Option<Vec<u32>> {
        lent_values::part_of(self, target)
    }

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }

    fn place(&self, numbers: Vec<u64>) {
        cells::place(self, numbers);
    }

    pointed! {
        sync Arc arc reserve_arc fill_arc let_go_arc dead_arc;
        rc Rc rc reserve_rc fill_rc let_go_rc dead_rc;
    }
}

/// Text and slices, whose size the value says, made of what they are read as.
macro_rules! pointed_unsized {
    ($($module:ident $pointer:ident $new:ident $reserve:ident $fill:ident $let_go:ident $dead:ident;)*) => {$(
        fn $new(read: Self::Read) -> $module::$pointer<Self> {
            $module::$pointer::from(read)
        }

        fn $reserve(input: &Input<'_>) -> Option<*const Self> {
            let length = Self::reserved(input)?;
            let reserved = $module::$pointer::into_raw(
                $module::$pointer::<[<Self as Unsized>::Element]>::new_uninit_slice(length),
            );
            Some(Self::sized(reserved.cast(), length))
        }

        unsafe fn $fill(at: *const Self, read: Self::Read) -> $module::$pointer<Self> {
            // SAFETY: the caller says `at` is an allocation of the one strong reference made here,
            // whose value nothing reads before it is written.
            unsafe {
                Self::write_into(at, read);
                $module::$pointer::from_raw(at)
            }
        }

        fn $let_go(held: $module::$pointer<Self>, parted: Parted<'_>) -> Result<bool, TooLong> {
            let last = $module::$pointer::strong_count(&held) == 1;
            if last {
                Self::part($module::$pointer::into_raw(held), parted, |at| {
                    // SAFETY: `at` is the reference just let go of, whose elements are moved out.
                    drop(unsafe { $module::$pointer::from_raw(at) });
                })?;
            }
            Ok(last)
        }

        fn $dead(_extent: usize) -> $module::Weak<Self> {
            $module::$pointer::downgrade(&$module::$pointer::<Self>::default())
        }
    )*};
}

/// A value whose size it says itself, written and let go of where it is.
trait Unsized: Held {
    type Element;

    /// How many elements the value `input` has next is of, where they may hold references.
    fn reserved(input: &Input<'_>) -> Option<usize>;

    fn sized(start: *const Self::Element, length: usize) -> *const Self;

    /// Writes the value into the allocation at `at`.
    ///
    /// # Safety
    ///
    /// `at` was reserved for this value, and nothing reads it before this returns.
    unsafe fn write_into(at: *const Self, read: Self::Read);

    /// What the allocation is let go of as, which runs no destructor of the value.
    type Emptied: ?Sized;

    /// Moves the value at `at` out as `parted` says, then frees the allocation through `free`.
    fn part(
        at: *const Self,
        parted: Parted<'_>,
        free: impl FnOnce(*const Self::Emptied),
    ) -> Result<(), TooLong>;
}

impl Unsized for str {
    type Element = u8;

    fn reserved(_input: &Input<'_>) -> Option<usize> {
        None
    }

    fn sized(start: *const u8, length: usize) -> *const str {
        ptr::slice_from_raw_parts(start, length) as *const str
    }

    unsafe fn write_into(at: *const str, read: Box<str>) {
        let start = at.cast::<u8>().cast_mut();
        // SAFETY: the caller says `at` has room for this text.
        unsafe { ptr::copy_nonoverlapping(read.as_ptr(), start, read.len()) };
    }

    type Emptied = str;

    fn part(
        at: *const str,
        parted: Parted<'_>,
        free: impl FnOnce(*const str),
    ) -> Result<(), TooLong> {
        let written = match parted {
            Parted::Forgotten => Ok(()),
            // SAFETY: the text lives until `free`.
            Parted::Given(output) => unsafe { &*at }.encode(output),
        };
        free(at);
        written
    }
}

impl<Element: Decode + Encode + Give + Forget> Unsized for [Element] {
    type Element = Element;

    /// A count the bytes left cannot have is refused as the elements are read.
    fn reserved(input: &Input<'_>) -> Option<usize> {
        let length = usize::try_from(u32::decode(&mut Input::new(input.rest())).ok()?).ok()?;
        (length <= input.rest().len()).then_some(length)
    }

    fn sized(start: *const Element, length: usize) -> *const [Element] {
        ptr::slice_from_raw_parts(start, length)
    }

    unsafe fn write_into(at: *const [Element], read: Box<[Element]>) {
        let start = at.cast::<Element>().cast_mut();
        for (index, element) in read.into_vec().into_iter().enumerate() {
            // SAFETY: the caller says `at` has room for as many elements as were read.
            unsafe { ptr::write(start.add(index), element) };
        }
    }

    type Emptied = [ManuallyDrop<Element>];

    fn part(
        at: *const [Element],
        parted: Parted<'_>,
        free: impl FnOnce(*const [ManuallyDrop<Element>]),
    ) -> Result<(), TooLong> {
        let start = at.cast::<Element>();
        // SAFETY: each element is read once, and the slice freed without dropping any.
        let mut elements = (0..at.len()).map(|index| unsafe { ptr::read(start.add(index)) });
        let written = match parted {
            Parted::Forgotten => {
                elements.for_each(Forget::forget);
                Ok(())
            }
            Parted::Given(output) => encode_length(at.len(), output)
                .and_then(|()| elements.try_for_each(|element| element.give(output))),
        };
        free(at as *const [ManuallyDrop<Element>]);
        written
    }
}

impl Held for str {
    type Read = Box<str>;

    fn read(input: &mut Input<'_>) -> Result<Box<str>, Malformed> {
        Box::<str>::decode(input)
    }

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }

    fn place(&self, _numbers: Vec<u64>) {}

    pointed_unsized! {
        sync Arc arc reserve_arc fill_arc let_go_arc dead_arc;
        rc Rc rc reserve_rc fill_rc let_go_rc dead_rc;
    }
}

impl<Element: Decode + Encode + Give + Forget> Held for [Element] {
    type Read = Box<[Element]>;

    fn read(input: &mut Input<'_>) -> Result<Box<[Element]>, Malformed> {
        Box::<[Element]>::decode(input)
    }

    fn located(&self, target: Target) -> Option<Vec<u32>> {
        lent_values::part_of_run(self, target)
    }

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }

    fn place(&self, numbers: Vec<u64>) {
        cells::place_elements(self, numbers);
    }

    pointed_unsized! {
        sync Arc arc reserve_arc fill_arc let_go_arc dead_arc;
        rc Rc rc reserve_rc fill_rc let_go_rc dead_rc;
    }
}
