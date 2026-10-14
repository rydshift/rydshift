pub struct Pair {
    pub low: u16,
    pub high: u32,
}

pub fn high_offset() -> usize {
    std::mem::offset_of!(Pair, high)
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory layout queries)
    //~^^ HELP set `wasm = true` in rydshift.toml, or pass `--wasm`
}
