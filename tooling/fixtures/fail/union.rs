//@ backend: typescript
pub union Bits {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (unions)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    pub int: u32,
    pub float: f32,
}
