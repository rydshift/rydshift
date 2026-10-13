//~ ERROR rydshift: Rust code too complex to compile without wasm (`transmute` calls)
pub fn bits(value: f32) -> u32 {
    // SAFETY: `f32` and `u32` have the same size and every bit pattern is a valid `u32`.
    unsafe { std::mem::transmute::<f32, u32>(value) }
}
