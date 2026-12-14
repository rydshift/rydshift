//! What a pointer to a value the island keeps says of it beside its address, as a word of the
//! island's.

use crate::__rydshift_extern_core::mem;
use crate::__rydshift_extern_core::ptr::DynMetadata;
use crate::__rydshift_extern_std::ptr;

/// What a pointer to a value says of it beside its address: nothing for a sized value, the
/// length of the slice or text a value ends in, or the vtable of the trait object it ends in.
pub trait Extent: Copy {
    /// Whether a pointer carries it, and so whether the host holds it beside the address.
    const CARRIED: bool;

    /// The metadata as one of the island's words.
    fn word(self) -> usize;

    /// The metadata `word` is.
    ///
    /// # Safety
    ///
    /// `word` was given by [`Extent::word`] for a pointer to a value of the same type.
    unsafe fn of_word(word: usize) -> Self;
}

impl Extent for () {
    const CARRIED: bool = false;

    fn word(self) -> usize {
        0
    }

    unsafe fn of_word(_word: usize) -> Self {}
}

impl Extent for usize {
    const CARRIED: bool = true;

    fn word(self) -> usize {
        self
    }

    unsafe fn of_word(word: usize) -> Self {
        word
    }
}

impl<Dyn: ?Sized> Extent for DynMetadata<Dyn> {
    const CARRIED: bool = true;

    fn word(self) -> usize {
        // SAFETY: the metadata of a trait object is a pointer to its vtable, which is as wide
        // as a thin pointer and is read as one.
        unsafe { mem::transmute_copy::<Self, *const ()>(&self) }.expose_provenance()
    }

    unsafe fn of_word(word: usize) -> Self {
        let vtable = ptr::with_exposed_provenance::<()>(word);
        // SAFETY: `word` is the exposed address of the vtable `word` was given for, as the
        // caller promises, and the metadata is that pointer.
        unsafe { mem::transmute_copy::<*const (), Self>(&vtable) }
    }
}
