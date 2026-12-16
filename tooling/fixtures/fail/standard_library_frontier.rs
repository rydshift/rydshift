// Standard-library items no runtime models. An allocator is a trait no runtime has, and the global
// allocator hands out raw memory, which only an island lets a program address.

pub fn allocator<A: std::alloc::GlobalAlloc>(held: &A) -> &A {
    //~^ ERROR rydshift: trait `std::alloc::GlobalAlloc` is not supported
    held
}

pub fn allocated(layout: std::alloc::Layout) -> *mut u8 {
    // SAFETY: the caller frees what it is given with the same layout.
    unsafe { std::alloc::alloc(layout) }
    //~^ ERROR (memory accesses through raw pointers): opt in to
}
