pub union Bits {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (unions)
    //~^^ HELP set `wasm = true` in rydshift.toml, or pass `--wasm`
    pub int: u32,
    pub float: f32,
}
