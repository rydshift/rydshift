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
        /// The name rustc writes of a type: a constant where the type is known, and read of the
        /// layout generic code is handed where it is not.
        TypeName = "core::any::type_name" | "core::intrinsics::type_name",
        /// The name of the type of what it is handed a reference to, which it does not read.
        TypeNameOfVal = "core::any::type_name_of_val",
    }
}
