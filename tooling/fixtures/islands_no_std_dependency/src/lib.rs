//! A dependency without the standard library whose functions are set aside for an island: what
//! is written into it for the island names the standard library, which the crate never declares.
//! One asks whether a procedural macro is running, which links `proc_macro` into the island.

#![no_std]

extern crate proc_macro;

/// Moves a raw pointer, which reaches memory through it and sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = core::ptr::null::<u8>().wrapping_add(0);
    };
}

/// A hash of `bytes`, each folded in by 31.
pub fn weigh(bytes: &[u8]) -> u32 {
    set_aside!();
    bytes.iter().fold(7_u32, |total, byte| {
        total.wrapping_mul(31).wrapping_add(u32::from(*byte))
    })
}

/// Whether a procedural macro is running, which in a program none is.
pub fn inside_macro() -> bool {
    set_aside!();
    proc_macro::is_available()
}
