/// Reads memory through a raw pointer, which no back end translates: an island function.
pub fn second_byte() -> u8 {
    let bytes = [7_u8, 8];
    // SAFETY: the pointer points at the first of two bytes, and one past it is the second.
    unsafe { *bytes.as_ptr().add(1) }
}
