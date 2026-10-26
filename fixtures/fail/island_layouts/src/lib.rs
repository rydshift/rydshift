//@ backend: typescript
// A layout query in an island is answered for the target the island is compiled for. Where
// that is not the answer the crate was analysed with, the island would not be the program the
// crate is, and its build stops at the query.
//~? ERROR the build of the island of `island_layouts` failed

use std::mem::{align_of, offset_of, size_of, size_of_val};

/// Its size and alignment are the same everywhere, and its fields are not in the same
/// places.
#[repr(C)]
pub struct Shifted {
    pub word: usize,
    pub first: u32,
    pub second: u32,
    pub wide: u64,
}

pub fn word() -> u32 {
    size_of::<usize>() as u32
    //~^ ERROR rydshift: a `usize` is 4 bytes in the island and 8 bytes where the crate is analysed: what is asked of its layout here has two answers
}

pub fn pointer() -> u32 {
    align_of::<*const u8>() as u32
    //~^ ERROR rydshift: a `*const u8` is aligned to 4 in the island and aligned to 8 where the crate is analysed: what is asked of its layout here has two answers
}

pub fn pair() -> u32 {
    size_of::<(usize, u8)>() as u32
    //~^ ERROR rydshift: a `(usize, u8)` is 8 bytes in the island and 16 bytes where the crate is analysed: what is asked of its layout here has two answers
}

pub fn words(count: u8) -> u32 {
    let words = [0_usize; 4];
    size_of_val(&words[..usize::from(count).min(4)]) as u32
    //~^ ERROR rydshift: a `[usize]` is 4 bytes an element in the island and 8 bytes an element where the crate is analysed: what is asked of its layout here has two answers
}

pub fn as_a_layout() -> u32 {
    std::alloc::Layout::new::<isize>().size() as u32
    //~^ ERROR rydshift: a `isize` is 4 bytes aligned to 4 in the island and 8 bytes aligned to 8 where the crate is analysed: what is asked of its layout here has two answers
}

pub fn shifted_field() -> u32 {
    offset_of!(Shifted, second) as u32
    //~^ ERROR rydshift: a `Shifted` is laid out with its fields at 0, 4, 8, 16 in the island and laid out with its fields at 0, 8, 12, 16 where the crate is analysed: what is asked of its layout here has two answers
}

/// The whole of it is the same size in the island, so this is no error.
pub fn shifted_size() -> u32 {
    (size_of::<Shifted>() + align_of::<Shifted>()) as u32
}

/// Asked of a type that is the same in the island.
pub fn wide() -> u32 {
    size_of::<u64>() as u32
}
