//@ backend: typescript
pub fn pause() {
    // SAFETY: `nop` reads and writes nothing.
    unsafe { core::arch::asm!("nop") }
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (inline assembly)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}
