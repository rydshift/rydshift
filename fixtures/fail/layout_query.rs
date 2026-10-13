//~ ERROR rydshift: Rust code too complex to compile without wasm (memory layout queries)
pub fn width() -> usize {
    std::mem::size_of::<u64>()
}
