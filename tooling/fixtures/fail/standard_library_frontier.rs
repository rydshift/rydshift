// Standard-library items no runtime models: an allocator hands out raw memory, which neither output
// language lets a program address.

pub fn allocator<A: std::alloc::GlobalAlloc>(held: &A) -> &A {
    //~^ ERROR rydshift: trait `std::alloc::GlobalAlloc` is not supported
    held
}

pub fn allocated(layout: std::alloc::Layout) -> *mut u8 {
    // SAFETY: the caller frees what it is given with the same layout.
    unsafe { std::alloc::alloc(layout) }
    //~^ ERROR rydshift: `std::alloc::alloc` is not supported
}
