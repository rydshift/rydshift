// A dependency with items that cannot be translated. Only those the package reaches, directly or
// through another item, are reported, and the rest of the crate is translated.

pub fn pointed() -> u32 {
    let value = 1_u32;
    let pointer: *const u32 = &value;
    // SAFETY: `pointer` points at `value`, which lives until the end of the function.
    unsafe { *pointer }
}

pub fn calls_pointed() -> u32 {
    pointed() + 1
}

pub fn nests_pointed() -> u32 {
    fn inner() -> u32 {
        pointed() + 2
    }
    inner() + 1
}

pub fn unreached() -> u32 {
    let value = 2_u32;
    let pointer: *const u32 = &value;
    // SAFETY: `pointer` points at `value`, which lives until the end of the function.
    unsafe { *pointer }
}

pub fn fine() -> u32 {
    7
}
