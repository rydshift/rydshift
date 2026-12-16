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
        /// A layout of the size and alignment it is handed, or `LayoutError` where the alignment
        /// is no power of two or the size rounded up to it passes `isize::MAX`.
        FromSizeAlign = "core::alloc::layout::Layout::from_size_align",
        Size = "core::alloc::layout::Layout::size",
        Align = "core::alloc::layout::Layout::align",
        /// The layout of what it is handed a reference to: of what a trait object was made of, a
        /// slice's or text's length of its element's, or the type's.
        ForValue = "core::alloc::layout::Layout::for_value",
        /// The driver's, never the program's: the layout it is handed, of an unsized tail, laid
        /// after the prefix of the type around it, with where the tail starts before its alignment
        /// is applied, the prefix's alignment and the alignment a `repr(packed)` caps the tail
        /// at, 0 where none does. Rust's `size_of_val` lays a tail so.
        Enclosing = "rydshift::layout::enclosing",
        /// The name rustc writes of a type: a constant where the type is known, and read of the
        /// layout generic code is handed where it is not.
        TypeName = "core::any::type_name" | "core::intrinsics::type_name",
        /// The name of the type of what it is handed a reference to, which it does not read.
        TypeNameOfVal = "core::any::type_name_of_val",
    }
}
