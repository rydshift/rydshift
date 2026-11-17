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
    /// `UnsafeCell::new`, `into_inner`, `get_mut` and `from_mut`: the same value, or the same
    /// place, with or without the cell around it.
    UnsafeCell,
    /// `mem::discriminant`: the discriminant of the variant a value is of.
    Discriminant,
    /// `ptr::fn_addr_eq`: equality of the code addresses of two function pointers.
    FunctionAddressEq,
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
        assert_eq!(MemFunction::parse("core::mem::unknown"), None);
    }
}
