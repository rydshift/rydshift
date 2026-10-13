unsafe extern "C" {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (foreign items)
    //~^^ HELP set `wasm = true` in rydshift.toml, or pass `--wasm`
    pub fn abs(value: i32) -> i32;
}
