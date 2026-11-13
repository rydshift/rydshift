// A trait object of a standard trait for which the runtime has no vtable: an allocator hands out
// raw memory, which neither output language lets a program address.

pub fn allocator() -> &'static dyn std::alloc::GlobalAlloc {
    //~^ ERROR rydshift: the type `dyn std::alloc::GlobalAlloc` is not supported
    &std::alloc::System
    //~^ ERROR rydshift: standard trait object `dyn GlobalAlloc` is not supported
    //~^^ ERROR rydshift: the constructor `std::alloc::System` is not supported
    //~^^^ ERROR rydshift: the type `std::alloc::System` is not supported
    //~^^^^ ERROR rydshift: the type `dyn std::alloc::GlobalAlloc` is not supported
}
