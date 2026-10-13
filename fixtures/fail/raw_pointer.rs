pub fn read(pointer: *const i32) -> i32 {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (raw pointers)
    //~^^ HELP set `wasm = true` in rydshift.toml, or pass `--wasm`
    // SAFETY: callers pass a valid, aligned pointer.
    unsafe { *pointer }
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (raw pointers)
}
