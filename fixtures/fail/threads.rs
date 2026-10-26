//@ backend: typescript
pub fn spawned() -> i32 {
    let handle = std::thread::spawn(|| 40 + 2);
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (threads)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    handle.join().unwrap_or(0)
}
