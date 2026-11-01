//@ backend: swift
// What Swift cannot express is an error where it is, unless the build opts in to islands.
pub fn spawned() -> i32 {
    let handle = std::thread::spawn(|| 40 + 2);
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (threads)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    handle.join().unwrap_or(0)
}
