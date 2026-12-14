// Standard-library items no runtime models: an allocator hands out raw memory, which neither output
// language lets a program address.

pub fn allocator<A: std::alloc::GlobalAlloc>(held: &A) -> &A {
    //~^ ERROR rydshift: trait `std::alloc::GlobalAlloc` is not supported
    held
}
