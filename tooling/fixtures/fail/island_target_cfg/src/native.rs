pub fn pointer_size() -> u32 {
    u32::try_from(std::mem::size_of::<*const u8>()).unwrap_or(0)
}
