//@ flags: --islands
// A function that only island code names needs no export, whatever it takes and gives. One
// that translated code names, or that code outside the crate can call, has to be reached
// through one.

fn width<Measured>() -> u32 {
    std::mem::size_of::<Measured>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `width` cannot be one: it is generic
}

/// Translated, and names the function above.
pub fn caller() -> u32 {
    width::<u64>()
}

/// Reachable from outside the crate, by whoever has a pointer to hand it.
pub fn exported(pointer: *const u8) -> u8 {
    //~^ ERROR rydshift: raw pointers need an island, and `exported` cannot be one: its parameter `pointer` is a `*const u8`
    // SAFETY: the caller says the byte is there.
    unsafe { pointer.read() }
}

const LENGTH: usize = std::mem::size_of::<u64>();
//~^ ERROR rydshift: memory layout queries need an island, and `LENGTH` cannot be one: it is not a function

/// Translated, and names the constant above.
pub fn length() -> u32 {
    LENGTH as u32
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
