//~ ERROR rydshift: Rust code too complex to compile without wasm (foreign items)
unsafe extern "C" {
    pub fn abs(value: i32) -> i32;
}
