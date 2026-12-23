//@ backend: typescript
pub fn read(pointer: *const i32) -> i32 {
    // SAFETY: callers pass a valid, aligned pointer.
    unsafe { pointer.read() }
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory accesses through raw pointers)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

/// A pointer cast to another type reads its memory as that type, by `cast` as by `as`.
pub fn recast<T: ?Sized>(pointer: *const T) -> *const u8 {
    pointer.cast::<u8>()
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory accesses through raw pointers)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

pub fn read_non_null(pointer: std::ptr::NonNull<i32>) -> i32 {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory accesses through raw pointers)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    // SAFETY: callers pass a valid, aligned pointer.
    unsafe { *pointer.as_ptr() }
}
