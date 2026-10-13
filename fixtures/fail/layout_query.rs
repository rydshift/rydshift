pub fn width() -> usize {
    std::mem::size_of::<u64>()
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory layout queries)
    //~^^ HELP set `wasm = true` in rydshift.toml, or pass `--wasm`
}
