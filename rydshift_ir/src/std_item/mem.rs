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
    /// `mem::discriminant`: the discriminant of the variant a value is of.
    Discriminant,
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
            "core::mem::manually_drop::ManuallyDrop::new"
            | "core::mem::manually_drop::ManuallyDrop::into_inner" => Self::ManuallyDrop,
            "core::mem::maybe_uninit::MaybeUninit::new" => Self::MaybeUninitNew,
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
