//! A value moved out of where it is into a box of its own, as its bits: what a value whose size
//! only a pointer to it knows is moved by.

use crate::__rydshift_extern_core::alloc::Layout;
use crate::__rydshift_extern_core::ptr::{self, Pointee};
use crate::__rydshift_extern_std::{alloc, boxed::Box};

use super::Extent;

/// A box of its own of the bits of the value at `from`.
///
/// # Safety
///
/// `from` is a live value's, and only one of it and the box given is dropped.
pub unsafe fn copied_box<Value: ?Sized>(from: *const Value) -> Box<Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    // SAFETY: the value is live, as the caller promises.
    let layout = Layout::for_value(unsafe { &*from });
    let into = if layout.size() == 0 {
        ptr::without_provenance_mut(layout.align())
    } else {
        // SAFETY: the layout is of a size that is not zero.
        unsafe { alloc::alloc(layout) }
    };
    if into.is_null() {
        alloc::handle_alloc_error(layout);
    }
    // SAFETY: `into` has room for the value, and is what a box of it is made of.
    unsafe {
        ptr::copy_nonoverlapping(from.cast::<u8>(), into, layout.size());
        Box::from_raw(ptr::from_raw_parts_mut(
            into.cast::<()>(),
            ptr::metadata(from),
        ))
    }
}
