//@ backend: typescript
unsafe extern "C" {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (foreign items)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    pub fn abs(value: i32) -> i32;
}
