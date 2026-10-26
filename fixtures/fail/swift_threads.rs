//@ backend: swift
// What Swift cannot express is an error where it is, and Swift has no island to set it aside in.
pub fn spawned() -> i32 {
    let handle = std::thread::spawn(|| 40 + 2);
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (threads)
    //~^^ HELP an island, which rustc compiles, is not hosted by the Swift back end
    handle.join().unwrap_or(0)
}
