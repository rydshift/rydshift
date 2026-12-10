// A dependency with items that cannot be translated. Only those the package reaches, directly or
// through another item, are reported, and the rest of the crate is translated.

pub fn pointed() -> u32 {
    let values = [1_u32, 2];
    let pointer: *const u32 = &values[0];
    // SAFETY: `pointer` points at the first of two values, which live until the end of the
    // function, and one past it is the second.
    unsafe { *pointer.add(1) }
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
    let values = [2_u32, 3];
    let pointer: *const u32 = &values[0];
    // SAFETY: `pointer` points at the first of two values, which live until the end of the
    // function, and one past it is the second.
    unsafe { *pointer.add(1) }
}

pub fn fine() -> u32 {
    7
}
