//@ flags: --islands
// A function that only island code names needs no export, whatever it takes and gives. One
// that translated code names, or that code outside the crate can call, has to be reached
// through one.

/// Reachable from outside the crate, by whoever has a pointer to hand it.
pub fn exported(pointer: *const u8) -> u8 {
    // SAFETY: the caller says the byte is there.
    unsafe { pointer.read() }
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `exported` cannot be one: its parameter `pointer` is a `*const u8`
}

fn only_from_an_island(pointer: *const u8) -> u8 {
    // SAFETY: its one caller hands a pointer to a byte.
    unsafe { pointer.read() }
}

/// An island function, and the only thing that names the function above: no error.
pub fn first(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    only_from_an_island(bytes.as_ptr())
}
