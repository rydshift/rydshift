//@ backend: typescript
// What waits on or reaches across threads is not translated to TypeScript: each is an error
// where it is used, and a type of one where it is declared. A function that runs a thread, or
// uses a channel, a `Condvar` or a `Barrier`, is set aside for an island instead, which this
// build has none of.

use std::sync::Condvar;
use std::sync::mpsc;

pub fn notified() {
    Condvar::new().notify_all();
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (threads): opt in to wasm, or simplify the code or its dependencies
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

pub fn channel() {
    let (_sender, _receiver) = mpsc::channel::<u32>();
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (threads): opt in to wasm, or simplify the code or its dependencies
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}
