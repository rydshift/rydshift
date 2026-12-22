//! A value the island keeps whose size only a pointer to it knows, as the value of an allocation
//! the program and the island share. The box the island keeps it in is the allocation, as a sized
//! one's is; one let go of moves out into a box of its own; and one whose value was dropped
//! before the island saw it is made of the metadata the program held its pointer with.

use crate::__rydshift_extern_core::alloc::Layout;
use crate::__rydshift_extern_core::mem::ManuallyDrop;
use crate::__rydshift_extern_core::ptr::{self, Pointee};
use crate::__rydshift_extern_std::{alloc, boxed::Box, rc, sync};

use super::super::handle::{Extent, Placed, bits};
use super::super::{Decode, Forget, Give, Input, Malformed, TooLong, homes};
use super::Parted;

/// Where the value `input` has next is kept, whose box the host gives up to be the allocation.
pub fn kept<Value: ?Sized>(input: &Input<'_>) -> Option<*const Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    let placed = Placed::<Value>::decode(&mut Input::new(input.rest())).ok()?;
    homes::come_home(placed.address.0);
    Some(placed.home().cast_const())
}

/// Reads past where the value `kept` found is kept.
pub fn skip_kept<Value: ?Sized>(input: &mut Input<'_>) -> Result<(), Malformed>
where
    <Value as Pointee>::Metadata: Extent,
{
    Placed::<Value>::decode(input).map(drop)
}

/// Lets go of the box `read`, whose value is another place's, without dropping the value.
pub fn forget_box<Value: ?Sized>(read: Box<Value>) {
    // SAFETY: a box of a value is a box of the value kept from dropping, with the same metadata.
    drop(unsafe { Box::from_raw(Box::into_raw(read) as *mut ManuallyDrop<Value>) });
}

/// A value of the layout the metadata `extent` is the word of says, of no bits that are read,
/// which nothing drops.
fn unfilled<Value: ?Sized>(extent: usize) -> Box<ManuallyDrop<Value>>
where
    <Value as Pointee>::Metadata: Extent,
{
    // SAFETY: the program wrote the word of the metadata of its pointer to a `Value`.
    let metadata = unsafe { <<Value as Pointee>::Metadata as Extent>::of_word(extent) };
    let nowhere: *const Value = ptr::from_raw_parts(ptr::null::<()>(), metadata);
    // SAFETY: the metadata is of a pointer to a value that was, whose size fits.
    let layout = unsafe { Layout::for_value_raw(nowhere) };
    let into = if layout.size() == 0 {
        ptr::without_provenance_mut(layout.align())
    } else {
        // SAFETY: the layout is of a size that is not zero.
        unsafe { alloc::alloc_zeroed(layout) }
    };
    if into.is_null() {
        alloc::handle_alloc_error(layout);
    }
    let made: *mut Value = ptr::from_raw_parts_mut(into.cast::<()>(), metadata);
    // SAFETY: `into` is an allocation of the value's layout, which a box of it is made of; what
    // it holds is moved and freed as bits alone, and never dropped.
    unsafe { Box::from_raw(made as *mut ManuallyDrop<Value>) }
}

macro_rules! wide_pointed {
    ($($module:ident $pointer:ident $boxed:ident $let_go:ident $dead:ident;)*) => {$(
        /// The value of `held`, the last strong reference, moved into a box of its own as the
        /// allocation is let go of, which drops nothing of it.
        fn $boxed<Value: ?Sized>(held: $module::$pointer<Value>) -> Box<Value>
        where
            <Value as Pointee>::Metadata: Extent,
        {
            let at = $module::$pointer::into_raw(held);
            // SAFETY: `at` is the last strong reference's, whose value moves into the box; the
            // allocation is let go of as one of a value that drops nothing.
            unsafe {
                let moved = bits::copied_box(at);
                drop($module::$pointer::from_raw(at as *const ManuallyDrop<Value>));
                moved
            }
        }

        /// Lets go of a strong reference, and of the value as `parted` says, with no destructor
        /// of the program's, where it was the last: true where it was.
        pub fn $let_go<Value: ?Sized>(
            held: $module::$pointer<Value>,
            parted: Parted<'_>,
        ) -> Result<bool, TooLong>
        where
            <Value as Pointee>::Metadata: Extent,
            Box<Value>: Give + Forget,
        {
            if $module::$pointer::strong_count(&held) != 1 {
                drop(held);
                return Ok(false);
            }
            parted.take($boxed(held)).map(|()| true)
        }

        /// A weak reference to an allocation whose value was dropped, of the value the metadata
        /// `extent` is the word of.
        pub fn $dead<Value: ?Sized>(extent: usize) -> $module::Weak<Value>
        where
            <Value as Pointee>::Metadata: Extent,
        {
            let made = $module::$pointer::<ManuallyDrop<Value>>::from(unfilled::<Value>(extent));
            let dead = $module::$pointer::downgrade(&made);
            drop(made);
            // SAFETY: a weak reference to a value kept from dropping is one to the value, with
            // the same metadata, and no strong one is left to read it.
            unsafe { $module::Weak::from_raw($module::Weak::into_raw(dead) as *const Value) }
        }
    )*};
}

wide_pointed! {
    rc Rc rc_boxed let_go_rc dead_rc;
    sync Arc arc_boxed let_go_arc dead_arc;
}
