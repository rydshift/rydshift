//@ backend: typescript
//@ flags: --islands
// An island takes from its host only what the runtime gives it, the system interface it is
// built for: an import of anything else is refused where it is declared.

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn host_random() -> u32;
    //~^ ERROR rydshift: the island of `island_host_import` takes `host_random` from `env`, which its host does not provide
}

pub fn roll() -> u32 {
    // SAFETY: the host function takes nothing and gives a number.
    unsafe { host_random() }
}
