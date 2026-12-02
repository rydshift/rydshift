//! Queries of Rust memory layouts.

parsed_items! {
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum LayoutFunction {
        SizeOf = "core::mem::size_of" | "core::intrinsics::size_of",
        SizeOfVal = "core::mem::size_of_val",
        AlignOf = "core::mem::align_of" | "core::intrinsics::align_of",
        AlignOfVal = "core::mem::align_of_val",
        OffsetOf = "core::intrinsics::offset_of",
        /// Whether the type has drop glue: its layout's `drop_free`, negated.
        NeedsDrop = "core::mem::needs_drop" | "core::intrinsics::needs_drop",
        New = "core::alloc::layout::Layout::new",
        Array = "core::alloc::layout::Layout::array",
        Size = "core::alloc::layout::Layout::size",
        Align = "core::alloc::layout::Layout::align",
    }
}
