pub fn spawned() -> i32 {
    let handle = std::thread::spawn(|| 40 + 2);
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (threads)
    //~^^ HELP set `wasm = true` in rydshift.toml, or pass `--wasm`
    handle.join().unwrap_or(0)
}
