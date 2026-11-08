//! What sets a function aside for the island: a read through a raw pointer, which nothing
//! translated can do.

/// `value`, read back through a raw pointer to a local holding it.
macro_rules! through_memory {
    ($value:expr) => {{
        let held = $value;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        unsafe { pointer.read() }
    }};
}

/// Sets the function it is written in aside.
macro_rules! set_aside {
    () => {
        let _ = $crate::aside::through_memory!(0_u8);
    };
}

pub(crate) use {set_aside, through_memory};
