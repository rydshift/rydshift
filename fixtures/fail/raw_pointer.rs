//~ ERROR rydshift: Rust code too complex to compile without wasm (raw pointers)
pub fn read(pointer: *const i32) -> i32 {
    // SAFETY: callers pass a valid, aligned pointer.
    unsafe { *pointer }
}
