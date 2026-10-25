//! The methods of `core::hash::Hasher`, which a call of one names whatever hasher it is on.

named_methods! {
    /// A method of `Hasher`.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum HasherMethod {
        Finish = "finish",
        Write = "write",
        WriteU8 = "write_u8",
        WriteU16 = "write_u16",
        WriteU32 = "write_u32",
        WriteU64 = "write_u64",
        WriteU128 = "write_u128",
        WriteUsize = "write_usize",
        WriteI8 = "write_i8",
        WriteI16 = "write_i16",
        WriteI32 = "write_i32",
        WriteI64 = "write_i64",
        WriteI128 = "write_i128",
        WriteIsize = "write_isize",
        WriteLengthPrefix = "write_length_prefix",
        WriteStr = "write_str",
    }
}

impl HasherMethod {
    /// The method of `Hasher` at `path`, the path of a method of the trait.
    pub fn of_path(path: &str) -> Option<Self> {
        Self::parse(path.strip_prefix("core::hash::Hasher::")?)
    }
}

named_methods! {
    /// A method of `BuildHasher`.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum BuildHasherMethod {
        BuildHasher = "build_hasher",
        HashOne = "hash_one",
    }
}
