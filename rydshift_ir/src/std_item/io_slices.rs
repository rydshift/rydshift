//! The buffers of vectored io: `IoSlice` and `IoSliceMut`, made of a slice of bytes, moved past
//! what a vectored read or write took, and given back as the slice they view.

parsed_items! {
    /// A function of `IoSlice` or `IoSliceMut`.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum IoSliceFunction {
        New = "core::io::io_slice::IoSlice::new",
        Advance = "core::io::io_slice::IoSlice::advance",
        AdvanceSlices = "core::io::io_slice::IoSlice::advance_slices",
        AsSlice = "core::io::io_slice::IoSlice::as_slice",
        MutNew = "core::io::io_slice::IoSliceMut::new",
        MutAdvance = "core::io::io_slice::IoSliceMut::advance",
        MutAdvanceSlices = "core::io::io_slice::IoSliceMut::advance_slices",
        MutIntoSlice = "core::io::io_slice::IoSliceMut::into_slice",
    }
}

impl IoSliceFunction {
    /// Whether the function is of `IoSliceMut`, whose buffers are written.
    pub const fn of_mutable(self) -> bool {
        match self {
            Self::New | Self::Advance | Self::AdvanceSlices | Self::AsSlice => false,
            Self::MutNew | Self::MutAdvance | Self::MutAdvanceSlices | Self::MutIntoSlice => true,
        }
    }
}
