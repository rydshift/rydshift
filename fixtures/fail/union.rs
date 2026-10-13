//~ ERROR rydshift: Rust code too complex to compile without wasm (unions)
pub union Bits {
    pub int: u32,
    pub float: f32,
}
