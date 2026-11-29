//@ backend: typescript
pub fn read(pointer: *const i32) -> i32 {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (raw pointers)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    // SAFETY: callers pass a valid, aligned pointer.
    unsafe { *pointer }
}
