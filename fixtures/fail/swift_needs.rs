//@ backend: swift
// What Swift cannot express is an error where it is, unless the build opts in to islands.
pub fn first(values: &[u32]) -> u32 {
    let start = values.as_ptr();
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (raw pointers)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    // SAFETY: the slice is not empty where this is called.
    unsafe { *start }
}
