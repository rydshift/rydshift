// A dependency with an item that cannot be translated, at its root and in a module.

pub fn pointed() -> u32 {
    held::pointed()
}

pub mod held {
    pub fn pointed() -> u32 {
        let values = [1_u32, 2];
        let pointer: *const u32 = &values[0];
        // SAFETY: `pointer` points at the first of two values, which live until the end of the
        // function, and one past it is the second.
        unsafe { *pointer.add(1) }
    }

    pub fn fine() -> u32 {
        7
    }
}
