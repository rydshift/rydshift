//@ backend: typescript
#[repr(C)]
pub struct Halves {
    pub low: u16,
    pub high: u16,
}

pub fn halves(value: Halves) -> [u16; 2] {
    // SAFETY: `Halves` is two `u16`s in declaration order with no padding.
    unsafe { std::mem::transmute::<Halves, [u16; 2]>(value) }
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (`transmute` calls)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}
