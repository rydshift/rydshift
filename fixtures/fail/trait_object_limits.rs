// A trait object of a standard trait for which the runtime has no vtable: an allocator hands out
// raw memory, which neither output language lets a program address.

pub fn allocator() -> &'static dyn std::alloc::GlobalAlloc {
    &std::alloc::System
    //~^ ERROR rydshift: standard trait object `dyn GlobalAlloc` is not supported
}
