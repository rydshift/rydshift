// Standard-library items no runtime models yet: a path of the operating system, and an
// allocator.

use std::path::PathBuf;

fn named(path: PathBuf) -> usize {
    //~^ ERROR rydshift: the type `std::path::PathBuf` is not supported
    path.as_os_str().len()
    //~^ ERROR rydshift: `std::ffi::OsStr::len` is not supported
}

pub fn called() -> usize {
    named(PathBuf::from("a/b"))
    //~^ ERROR rydshift: the type `std::path::PathBuf` is not supported
    //~^^ ERROR rydshift: the type `std::ffi::OsStr` is not supported
}

// An allocator hands out raw memory, which neither output language lets a program address.
pub fn allocator<A: std::alloc::GlobalAlloc>(held: &A) -> &A {
    //~^ ERROR rydshift: trait `std::alloc::GlobalAlloc` is not supported
    held
}
