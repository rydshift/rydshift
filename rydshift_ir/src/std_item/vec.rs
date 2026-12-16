//! `Vec`, array, and slice operations.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum VecFunction {
    New,
    WithCapacity,
    IntoIter,
    BoxIntoVec,
    Push,
    WriteBoxViaMove,
    BoxNewUninit,
    BoxNew,
    /// What a box holds, leaked: a mutable borrow of it that lives as long as the program.
    BoxLeak,
    Len,
    Iter,
    Pop,
    Clear,
    First,
    IsEmpty,
    ToVec,
    AsSlice,
    IntoBoxedSlice,
    Insert,
    Remove,
    SwapRemove,
    Dedup,
    DedupByKey,
    Retain,
    Truncate,
    Drain,
    /// An iterator that takes out of a range of the vector what its closure picks, as it steps.
    ExtractIf,
    Splice,
    Extend,
    /// `Extend::extend_one` and `extend_reserve`, which the resolver makes calls of the impl's.
    ExtendOne,
    ExtendReserve,
    ExtendFromSlice,
    SplitOff,
    FromElem,
    Resize,
    ResizeWith,
    RetainMut,
    DedupBy,
    IntoVec,
    Capacity,
    Reserve,
    ReserveExact,
    /// Room as `reserve` makes it, or a `TryReserveError` where it cannot be laid out.
    TryReserve,
    TryReserveExact,
    ShrinkToFit,
    ShrinkTo,
    SpareCapacityMut,
    SetLen,
}

impl VecFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "alloc::vec::Vec::new" => Self::New,
            "alloc::vec::Vec::with_capacity" => Self::WithCapacity,
            "core::iter::traits::collect::IntoIterator::into_iter" => Self::IntoIter,
            "alloc::boxed::box_assume_init_into_vec_unsafe" => Self::BoxIntoVec,
            "alloc::vec::Vec::push" => Self::Push,
            "core::intrinsics::write_box_via_move"
            | "alloc::intrinsics::write_box_via_move"
            | "alloc::boxed::Box::write" => Self::WriteBoxViaMove,
            "alloc::boxed::Box::new_uninit" => Self::BoxNewUninit,
            "alloc::boxed::Box::new" => Self::BoxNew,
            "alloc::boxed::Box::leak" => Self::BoxLeak,
            "alloc::vec::Vec::len" => Self::Len,
            "core::slice::slice::iter" | "core::array::array::iter" => Self::Iter,
            "alloc::vec::Vec::pop" => Self::Pop,
            "alloc::vec::Vec::clear" => Self::Clear,
            "core::slice::slice::first" => Self::First,
            "core::slice::slice::is_empty" | "alloc::vec::Vec::is_empty" => Self::IsEmpty,
            "core::slice::slice::to_vec" | "alloc::slice::slice::to_vec" => Self::ToVec,
            // A vector and a slice of all of one expose the same elements; a leaked vector is
            // moved into the slice, which nothing drops.
            "alloc::vec::Vec::as_slice"
            | "alloc::vec::Vec::as_mut_slice"
            | "alloc::vec::Vec::leak"
            | "core::array::array::as_slice" => Self::AsSlice,
            "alloc::vec::Vec::into_boxed_slice" => Self::IntoBoxedSlice,
            // A boxed slice is its elements: the vector made of them holds no more.
            "alloc::slice::slice::into_vec" | "core::slice::slice::into_vec" => Self::IntoVec,
            "alloc::vec::Vec::insert" => Self::Insert,
            "alloc::vec::Vec::remove" => Self::Remove,
            "alloc::vec::Vec::swap_remove" => Self::SwapRemove,
            "alloc::vec::Vec::dedup" => Self::Dedup,
            "alloc::vec::Vec::dedup_by_key" => Self::DedupByKey,
            "alloc::vec::Vec::retain" => Self::Retain,
            "alloc::vec::Vec::truncate" => Self::Truncate,
            "alloc::vec::Vec::drain" => Self::Drain,
            "alloc::vec::Vec::extract_if" => Self::ExtractIf,
            "alloc::vec::Vec::splice" => Self::Splice,
            "core::iter::traits::collect::Extend::extend" => Self::Extend,
            "core::iter::traits::collect::Extend::extend_one" => Self::ExtendOne,
            "core::iter::traits::collect::Extend::extend_reserve" => Self::ExtendReserve,
            "alloc::vec::Vec::extend_from_slice" => Self::ExtendFromSlice,
            "alloc::vec::Vec::split_off" => Self::SplitOff,
            "alloc::vec::from_elem" => Self::FromElem,
            "alloc::vec::Vec::resize" => Self::Resize,
            "alloc::vec::Vec::resize_with" => Self::ResizeWith,
            "alloc::vec::Vec::retain_mut" => Self::RetainMut,
            "alloc::vec::Vec::dedup_by" => Self::DedupBy,
            "alloc::vec::Vec::capacity" => Self::Capacity,
            "alloc::vec::Vec::reserve" => Self::Reserve,
            "alloc::vec::Vec::reserve_exact" => Self::ReserveExact,
            "alloc::vec::Vec::try_reserve" => Self::TryReserve,
            "alloc::vec::Vec::try_reserve_exact" => Self::TryReserveExact,
            "alloc::vec::Vec::shrink_to_fit" => Self::ShrinkToFit,
            "alloc::vec::Vec::shrink_to" => Self::ShrinkTo,
            "alloc::vec::Vec::spare_capacity_mut" => Self::SpareCapacityMut,
            "alloc::vec::Vec::set_len" => Self::SetLen,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::VecFunction;

    #[test]
    fn parses_vec_functions() {
        assert_eq!(
            VecFunction::parse("alloc::vec::Vec::new"),
            Some(VecFunction::New)
        );
        assert_eq!(VecFunction::parse("alloc::vec::Vec::unknown"), None);
    }
}
