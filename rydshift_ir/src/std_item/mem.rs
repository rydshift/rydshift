//! Operations on places from `core::mem`.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum MemFunction {
    Swap,
    Replace,
    Take,
    Drop,
    /// `mem::forget`: the value is never dropped.
    Forget,
    /// `ManuallyDrop::new` and `ManuallyDrop::into_inner`: the same value, with or without the
    /// drop glue that runs for it.
    ManuallyDrop,
    /// `MaybeUninit::new`: the value is stored without acquiring drop glue.
    MaybeUninitNew,
    /// `MaybeUninit::uninit`: a value no code reads before it is written.
    MaybeUninitUninit,
    /// `MaybeUninit::assume_init` and `assume_init_read`: the value in the slot, taken.
    MaybeUninitAssume,
    /// `UnsafeCell::new`, `into_inner`, `get_mut` and `from_mut`: the same value, or the same
    /// place, with or without the cell around it.
    UnsafeCell,
    /// `mem::discriminant`: the discriminant of the variant a value is of.
    Discriminant,
    /// `ptr::fn_addr_eq`: equality of the code addresses of two function pointers.
    FunctionAddressEq,
    /// `ptr::null` and `ptr::null_mut`: a pointer at no value.
    PointerNull,
    /// `ptr::eq`: equality of two pointers, their addresses and what a wide one carries.
    PointerEq,
    /// `ptr::addr_eq`: equality of the addresses of two pointers alone.
    PointerAddressEq,
    /// A pointer's `is_null`.
    PointerIsNull,
    /// A pointer's `as_ref` and `as_mut`: a reference to the value, or none at a null pointer.
    PointerAsRef,
    /// A pointer's `cast`, `cast_mut` and `cast_const`: the same pointer as another type.
    PointerCast,
    /// A pointer's `addr` and `expose_provenance`: its address.
    PointerAddress,
    /// `as_ptr` and `as_mut_ptr` of a slice or a vector: a pointer at its first element, or where
    /// it would lie where there is none.
    ElementsPointer,
    /// `as_ptr` and `as_mut_ptr` of text, handed the pointer to the text: a pointer at its first
    /// byte, which lies where the text does.
    TextPointer,
    /// `Arc::into_raw` and `Rc::into_raw`: a pointer at the value, whose count is never
    /// decremented.
    CounterIntoRaw,
    /// `Arc::from_raw` and `Rc::from_raw`: the reference `into_raw` gave a pointer for.
    CounterFromRaw,
    /// `Box::from_raw`: the box whose value the pointer `Box::into_raw` gave points at, where that
    /// value lies.
    BoxFromRaw,
}

impl MemFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::mem::swap" => Self::Swap,
            "core::mem::replace" => Self::Replace,
            "core::mem::take" => Self::Take,
            "core::mem::drop" => Self::Drop,
            "core::mem::forget" => Self::Forget,
            "core::mem::discriminant" => Self::Discriminant,
            "core::ptr::fn_addr_eq" => Self::FunctionAddressEq,
            "core::ptr::null" | "core::ptr::null_mut" => Self::PointerNull,
            "core::ptr::eq" => Self::PointerEq,
            "core::ptr::addr_eq" => Self::PointerAddressEq,
            "core::ptr::const_ptr::is_null" | "core::ptr::mut_ptr::is_null" => Self::PointerIsNull,
            "core::ptr::const_ptr::as_ref"
            | "core::ptr::mut_ptr::as_ref"
            | "core::ptr::mut_ptr::as_mut" => Self::PointerAsRef,
            "core::ptr::const_ptr::cast"
            | "core::ptr::const_ptr::cast_mut"
            | "core::ptr::mut_ptr::cast"
            | "core::ptr::mut_ptr::cast_const" => Self::PointerCast,
            "core::ptr::const_ptr::addr"
            | "core::ptr::mut_ptr::addr"
            | "core::ptr::const_ptr::expose_provenance"
            | "core::ptr::mut_ptr::expose_provenance" => Self::PointerAddress,
            "core::slice::slice::as_ptr"
            | "core::slice::slice::as_mut_ptr"
            | "alloc::vec::Vec::as_ptr"
            | "alloc::vec::Vec::as_mut_ptr" => Self::ElementsPointer,
            "core::str::str::as_ptr" | "core::str::str::as_mut_ptr" => Self::TextPointer,
            "alloc::rcs::arc::Arc::into_raw" | "alloc::rcs::rc::Rc::into_raw" => {
                Self::CounterIntoRaw
            }
            "alloc::rcs::arc::Arc::from_raw" | "alloc::rcs::rc::Rc::from_raw" => {
                Self::CounterFromRaw
            }
            "alloc::boxed::Box::from_raw" => Self::BoxFromRaw,
            "core::mem::manually_drop::ManuallyDrop::new"
            | "core::mem::manually_drop::ManuallyDrop::into_inner" => Self::ManuallyDrop,
            "core::mem::maybe_uninit::MaybeUninit::new" => Self::MaybeUninitNew,
            "core::mem::maybe_uninit::MaybeUninit::uninit" => Self::MaybeUninitUninit,
            "core::cell::UnsafeCell::new"
            | "core::cell::UnsafeCell::into_inner"
            | "core::cell::UnsafeCell::get_mut"
            | "core::cell::UnsafeCell::from_mut" => Self::UnsafeCell,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::MemFunction;

    #[test]
    fn parses_memory_functions() {
        assert_eq!(
            MemFunction::parse("core::mem::swap"),
            Some(MemFunction::Swap)
        );
        assert_eq!(
            MemFunction::parse("core::mem::manually_drop::ManuallyDrop::into_inner"),
            Some(MemFunction::ManuallyDrop)
        );
        assert_eq!(
            MemFunction::parse("alloc::vec::Vec::as_mut_ptr"),
            Some(MemFunction::ElementsPointer)
        );
        assert_eq!(
            MemFunction::parse("core::str::str::as_mut_ptr"),
            Some(MemFunction::TextPointer)
        );
        assert_eq!(MemFunction::parse("core::mem::unknown"), None);
    }
}
